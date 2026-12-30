//! The copies on disk: what they are called, and which have been kept long enough.
//!
//! A copy still holds whatever was deleted after it was made, so each kind has an age it never
//! passes as well as a number.
//!
//! Only a name this file could have written is ever listed, and so ever removed: a copy somebody
//! renamed is theirs.

use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Duration, NaiveDateTime, Utc};

/// Two, because an update can be followed by the one that was meant to repair it, or stop halfway
/// and be tried again: either makes a second copy, and the way back to a server that worked is then
/// the first.
const UPDATES_KEPT: usize = 2;

/// Long enough to notice that an update went wrong, and as long as anything deleted may last.
const UPDATE_DAYS: i64 = 14;

const STAMP: &str = "%Y%m%dT%H%M%SZ";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Daily,
    BeforeUpdate,
}

impl Kind {
    fn prefix(self) -> &'static str {
        match self {
            Kind::Daily => "agro-daily-v",
            Kind::BeforeUpdate => "agro-before-update-v",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub path: PathBuf,
    /// The schema version of the database inside.
    pub version: i64,
    pub taken: DateTime<Utc>,
}

impl Snapshot {
    pub fn named(dir: &Path, kind: Kind, version: i64, taken: DateTime<Utc>) -> Self {
        let name = format!("{}{version}-{}.db", kind.prefix(), taken.format(STAMP));
        Snapshot {
            path: dir.join(name),
            version,
            taken,
        }
    }

    fn parse(path: PathBuf, kind: Kind) -> Option<Self> {
        let name = path.file_name()?.to_str()?;
        let (version, stamp) = name
            .strip_prefix(kind.prefix())?
            .strip_suffix(".db")?
            .split_once('-')?;
        let version = version.parse().ok()?;
        let taken = NaiveDateTime::parse_from_str(stamp, STAMP).ok()?.and_utc();
        Some(Snapshot {
            path,
            version,
            taken,
        })
    }
}

/// The copies of one kind, newest first. A folder that does not exist yet has none.
pub fn list(dir: &Path, kind: Kind) -> io::Result<Vec<Snapshot>> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut found = Vec::new();
    for entry in entries {
        found.extend(Snapshot::parse(entry?.path(), kind));
    }
    found.sort_by_key(|copy| std::cmp::Reverse(copy.taken));
    Ok(found)
}

/// Removes the copies made before updates that are no longer wanted: all but the last of each
/// schema version, all but the last two of those, and any past their age.
pub fn prune_updates(dir: &Path, now: DateTime<Utc>) -> io::Result<()> {
    let mut versions = HashSet::new();
    for copy in list(dir, Kind::BeforeUpdate)? {
        let latest_of_its_version = versions.insert(copy.version);
        let kept = latest_of_its_version
            && versions.len() <= UPDATES_KEPT
            && now - copy.taken <= Duration::days(UPDATE_DAYS);
        if !kept {
            std::fs::remove_file(&copy.path)?;
        }
    }
    Ok(())
}

/// Removes the daily copies that are no longer wanted.
///
/// `keep` is a number of copies and of days. With `keep_newest`, the newest stays however old it is:
/// it is only that old because nothing has changed since. `forgotten` is when an account was last
/// deleted, and no copy from before then stays.
pub fn prune_daily(
    dir: &Path,
    keep: usize,
    keep_newest: bool,
    forgotten: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> io::Result<()> {
    let days = i64::try_from(keep).unwrap_or(i64::MAX);
    for (place, copy) in list(dir, Kind::Daily)?.into_iter().enumerate() {
        let wanted =
            (place == 0 && keep_newest) || (place < keep && (now - copy.taken).num_days() < days);
        if !wanted || predates(&copy, forgotten) {
            std::fs::remove_file(&copy.path)?;
        }
    }
    Ok(())
}

/// Whether a copy was made before the last account was deleted, and so may still have it.
pub fn predates(copy: &Snapshot, forgotten: Option<DateTime<Utc>>) -> bool {
    forgotten.is_some_and(|at| copy.taken <= at)
}
