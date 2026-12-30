//! Making one copy.
//!
//! `VACUUM INTO` reads one consistent state while the server goes on writing, and leaves out the
//! free pages, where rows that were deleted can still be read.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

use chrono::{DateTime, Utc};
use rusqlite::{Connection, OpenFlags};

use super::disk::{
    create_private_dir, create_private_file, discard_partial, free_space, sync_dir, PARTIAL,
};
use super::shelf::{Kind, Snapshot};

/// Left free on the disk, for the server to go on writing.
const RESERVE: u64 = 64 * 1024 * 1024;

#[derive(Debug)]
pub enum CopyError {
    Disk(io::Error),
    NoRoom { needed: u64, free: u64 },
    Database(rusqlite::Error),
    Damaged(String),
}

impl fmt::Display for CopyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CopyError::Disk(error) => write!(f, "{error}"),
            CopyError::NoRoom { needed, free } => write!(
                f,
                "it needs {} MB free and the disk has {} MB",
                megabytes(*needed),
                megabytes(*free)
            ),
            CopyError::Database(error) => write!(f, "SQLite answered: {error}"),
            CopyError::Damaged(what) => write!(f, "the copy did not pass its check: {what}"),
        }
    }
}

impl From<rusqlite::Error> for CopyError {
    fn from(error: rusqlite::Error) -> Self {
        CopyError::Database(error)
    }
}

impl From<io::Error> for CopyError {
    fn from(error: io::Error) -> Self {
        CopyError::Disk(error)
    }
}

fn megabytes(bytes: u64) -> u64 {
    bytes.div_ceil(1024 * 1024)
}

/// The database being copied, on a connection of its own.
pub struct Source {
    path: PathBuf,
    conn: Connection,
}

impl Source {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        // Writable, though nothing here writes, because after a crash the first to open the file
        // may have to put it back in order. Never created.
        let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = Connection::open_with_flags(path, flags)?;
        conn.pragma_update(None, "busy_timeout", 5000)?;
        Ok(Source {
            path: path.to_path_buf(),
            conn,
        })
    }

    pub fn version(&self) -> rusqlite::Result<i64> {
        self.number("PRAGMA user_version")
    }

    /// Whether there is anything in it worth a copy: everything a server holds belongs to an
    /// account.
    pub fn has_accounts(&self) -> rusqlite::Result<bool> {
        let users =
            "SELECT EXISTS (SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'users')";
        Ok(self.number(users)? == 1 && self.number("SELECT EXISTS (SELECT 1 FROM users)")? == 1)
    }

    /// When the database was last written to, going by its files.
    fn changed(&self) -> io::Result<SystemTime> {
        let main = std::fs::metadata(&self.path)?.modified()?;
        let mut log = self.path.as_os_str().to_os_string();
        log.push("-wal");
        match std::fs::metadata(log) {
            Ok(log) => Ok(main.max(log.modified()?)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(main),
            Err(error) => Err(error),
        }
    }

    /// Whether nothing was written since `copy` was made, which [`Self::copy_to`] dates by its
    /// contents.
    pub fn is_unchanged_since(&self, copy: &Snapshot) -> io::Result<bool> {
        Ok(std::fs::metadata(&copy.path)?.modified()? >= self.changed()?)
    }

    fn number(&self, sql: &str) -> rusqlite::Result<i64> {
        self.conn.query_row(sql, [], |row| row.get(0))
    }

    /// How large the copy will be, at most.
    fn size(&self) -> rusqlite::Result<u64> {
        let used = self.number(
            "SELECT (page_count - freelist_count) * page_size
               FROM pragma_page_count, pragma_freelist_count, pragma_page_size",
        )?;
        Ok(u64::try_from(used).unwrap_or(0))
    }

    /// Writes a copy into `dir`, checks it, and only then gives it its name.
    pub fn copy_to(&self, dir: &Path, kind: Kind, now: DateTime<Utc>) -> Result<(), CopyError> {
        let started = Instant::now();
        create_private_dir(dir)?;
        discard_partial(dir)?;
        check_room(self.size()?, free_space(dir)?)?;

        let partial = dir.join(PARTIAL);
        let made = self.fill(&partial).and_then(|version| {
            let copy = Snapshot::named(dir, kind, version, now);
            std::fs::rename(&partial, &copy.path)?;
            sync_dir(dir)?;
            Ok(copy)
        });
        let copy = match made {
            Ok(copy) => copy,
            Err(why) => {
                if let Err(error) = discard_partial(dir) {
                    tracing::warn!("Could not remove {}: {error}", partial.display());
                }
                return Err(why);
            }
        };
        let size = std::fs::metadata(&copy.path)?.len();
        tracing::info!(
            "Copied the database to {} ({} MB in {:.1} s)",
            copy.path.display(),
            megabytes(size),
            started.elapsed().as_secs_f64()
        );
        Ok(())
    }

    /// Fills `partial` and checks it. Returns the schema version it holds.
    fn fill(&self, partial: &Path) -> Result<i64, CopyError> {
        let name = partial.to_str().ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "SQLite needs a UTF-8 path")
        })?;
        // Before the copy starts: a write that lands while it runs has to count as a change.
        let changed = self.changed()?;
        // Created here so that it is never readable by anyone else. SQLite takes an empty file.
        let file = create_private_file(partial)?;
        self.conn.execute("VACUUM INTO ?1", [name])?;

        let copy = Connection::open_with_flags(partial, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        let verdict: String = copy.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
        if verdict != "ok" {
            return Err(CopyError::Damaged(verdict));
        }
        let version = copy.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        drop(copy);

        file.set_modified(changed)?;
        file.sync_all()?;
        Ok(version)
    }
}

/// `free` is `None` where the system does not say.
pub(super) fn check_room(size: u64, free: Option<u64>) -> Result<(), CopyError> {
    let needed = size.saturating_add(RESERVE);
    match free {
        Some(free) if free < needed => Err(CopyError::NoRoom { needed, free }),
        _ => Ok(()),
    }
}
