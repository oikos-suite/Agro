//! The daily copy.

use std::path::Path;

use chrono::{DateTime, Duration, Utc};

use super::config::Config;
use super::copy::{CopyError, Source};
use super::disk::discard_partial;
use super::shelf::{self, Kind, Snapshot};
use crate::db::Db;
use crate::features::Feature;

/// A little under a day, so that an hourly pass does not slip an hour later every day.
const DUE_AFTER_MINUTES: i64 = 23 * 60 + 30;

/// Makes a copy if one is due, then removes what is no longer to be kept.
///
/// Nothing is removed when the copy fails: if it failed because the database is damaged, the older
/// ones are all there is.
pub fn pass(
    db: &Db,
    database: &Path,
    config: &Config,
    now: DateTime<Utc>,
) -> Result<(), CopyError> {
    let dir = &config.dir;
    discard_partial(dir)?;
    shelf::prune_updates(dir, now)?;

    let wanted = config.keep > 0 && Feature::DatabaseCopies.is_on(db);
    let forgotten = db.last_account_deletion()?;
    if wanted {
        let source = Source::open(database)?;
        let newest = shelf::list(dir, Kind::Daily)?;
        if is_due(&source, newest.first(), forgotten, now)? {
            source.copy_to(dir, Kind::Daily, now)?;
        }
    }
    shelf::prune_daily(dir, config.keep, wanted, forgotten, now)?;
    Ok(())
}

fn is_due(
    source: &Source,
    newest: Option<&Snapshot>,
    forgotten: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
) -> Result<bool, CopyError> {
    if !source.has_accounts()? {
        return Ok(false);
    }
    let Some(newest) = newest else {
        return Ok(true);
    };
    // One without the deleted account has to exist before those that have it can go.
    if shelf::predates(newest, forgotten) {
        return Ok(true);
    }
    if now - newest.taken < Duration::minutes(DUE_AFTER_MINUTES) {
        return Ok(false);
    }
    Ok(!source.is_unchanged_since(newest)?)
}
