//! The copy made before an update changes the schema.

use std::fmt;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};

use super::config::Config;
use super::copy::{CopyError, Source};
use super::shelf::{self, Kind};

/// Why the server did not start. Printed as it is written here, whichever way it is asked for:
/// `main` prints its error with `Debug`.
pub struct UpdateRefused {
    dir: PathBuf,
    why: CopyError,
}

impl fmt::Display for UpdateRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "Agro did not start. This version updates the database, and could not first make a \
             copy of it in {}: {}.\n\
             The database is as it was. Fix that, or set AGRO_SNAPSHOT_DIR to another folder.\n\
             To update without a copy, and with no way back, start once with AGRO_SKIP_UPDATE_COPY=1.",
            self.dir.display(),
            self.why
        )
    }
}

impl fmt::Debug for UpdateRefused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for UpdateRefused {}

/// Copies the database if opening it with this version would change its schema.
///
/// Does nothing for a database that does not exist yet, holds no account or is up to date.
pub fn copy_before(
    database: &Path,
    config: &Config,
    now: DateTime<Utc>,
) -> Result<(), Box<dyn std::error::Error>> {
    if config.skip_before_update {
        tracing::warn!("AGRO_SKIP_UPDATE_COPY is set: updates change the database with no copy");
        return Ok(());
    }
    if !database.try_exists()? {
        return Ok(());
    }
    let source = Source::open(database)?;
    if source.version()? >= crate::db::schema_version() || !source.has_accounts()? {
        return Ok(());
    }
    make(&source, &config.dir, now).map_err(|why| {
        UpdateRefused {
            dir: config.dir.clone(),
            why,
        }
        .into()
    })
}

fn make(source: &Source, dir: &Path, now: DateTime<Utc>) -> Result<(), CopyError> {
    let version = source.version()?;
    let last = shelf::list(dir, Kind::BeforeUpdate)?
        .into_iter()
        .find(|copy| copy.version == version);
    // An update that fails is tried again at every restart, which can be every few seconds.
    if let Some(last) = last {
        if source.is_unchanged_since(&last)? {
            return Ok(());
        }
    }
    source.copy_to(dir, Kind::BeforeUpdate, now)?;
    if let Err(error) = shelf::prune_updates(dir, now) {
        tracing::warn!(
            "Older copies in {} could not be removed: {error}",
            dir.display()
        );
    }
    Ok(())
}
