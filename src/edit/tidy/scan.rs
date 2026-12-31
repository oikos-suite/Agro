//! Checking the whole library: count, read what changed, then look for problems.
//!
//! One file at a time on one blocking thread, and one folder's files in memory, so a small machine
//! with a large library stays usable while it runs.

use super::state::{Outcome, Phase, TidyState};
use super::{analyse, read};
use crate::db::tidy::TidyScan;
use crate::db::Db;
use crate::edit::change::{parent_of, Change};
use crate::edit::files;
use crate::AppState;
use std::collections::{BTreeSet, HashSet};
use std::path::Path;

/// How many files are tried for writing before the library is called read-only.
const WRITE_TRIES: usize = 20;

/// Starts a check in the background, after [`TidyState::begin`] gave it the place.
pub fn spawn(state: AppState, root: std::path::PathBuf) {
    tokio::spawn(async move {
        let (db, edit) = (state.db.clone(), state.edit.clone());
        let ran = tokio::task::spawn_blocking(move || whole(&db, &root, &edit.tidy)).await;
        let outcome = match ran {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(error)) => Outcome::Failed(error),
            Err(error) => Outcome::Failed(format!("the check stopped unexpectedly: {error}")),
        };
        if let Outcome::Failed(error) = &outcome {
            tracing::warn!("edit: checking the library failed: {error}");
        }
        state.edit.tidy.end(outcome);
    });
}

/// One check from beginning to end.
pub fn whole(db: &Db, root: &Path, state: &TidyState) -> Result<Outcome, String> {
    let mut left = vec![String::new()];
    while let Some(folder) = left.pop() {
        if state.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        match files::list(root, &folder) {
            Ok(listing) => {
                state.counted(listing.audio.len() as u64);
                left.extend(
                    listing
                        .folders
                        .iter()
                        .map(|name| files::join(&folder, name)),
                );
            }
            Err(error) if folder.is_empty() => return Err(error),
            // Said once, by the reading below, which lists it as a folder that cannot be read.
            Err(_) => {}
        }
    }

    state.enter(Phase::Reading);
    let mut seen = HashSet::new();
    let mut tries = 0;
    let mut writable = false;
    let mut left = vec![String::new()];
    while let Some(folder) = left.pop() {
        state.reading(&folder);
        let found = read::folder(db, root, &folder, || {
            state.read_one();
            !state.is_cancelled()
        })?;
        if state.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        if let Some(track) = found
            .first_track
            .filter(|_| !writable && tries < WRITE_TRIES)
        {
            tries += 1;
            writable = can_write(&root.join(track));
        }
        left.extend(
            found
                .folders
                .iter()
                .rev()
                .map(|name| files::join(&folder, name)),
        );
        seen.insert(folder);
    }
    let kept = |e: rusqlite::Error| format!("the check could not be recorded: {e}");
    db.keep_tidy_folders(&seen).map_err(kept)?;

    state.enter(Phase::Comparing);
    let scan = TidyScan {
        finished_at: chrono::Utc::now().timestamp(),
        files: db.tidy_track_count().map_err(kept)?,
        writable: writable || tries == 0,
    };
    match analyse::list(db, state, &scan, || state.is_cancelled())? {
        true => Ok(Outcome::Finished),
        false => Ok(Outcome::Cancelled),
    }
}

/// Opens the file as an edit would, and changes nothing in it.
fn can_write(track: &Path) -> bool {
    std::fs::OpenOptions::new().write(true).open(track).is_ok()
}

/// Reads again the folders a batch touched and lists the problems anew, so that a fixed problem is
/// gone from the list and the others of the same album can still be fixed. Does nothing on a
/// server that was never checked.
pub async fn follow(state: &AppState, batch_id: &str) {
    let Some(root) = state.storage.library_root.clone() else {
        return;
    };
    let (db, edit, batch) = (state.db.clone(), state.edit.clone(), batch_id.to_string());
    let ran = tokio::task::spawn_blocking(move || refresh(&db, &root, &edit.tidy, &batch)).await;
    let outcome = ran.map_err(|e| e.to_string()).and_then(|inner| inner);
    if let Err(error) = outcome {
        tracing::warn!("edit: the list of problems could not follow a batch: {error}");
    }
}

fn refresh(db: &Db, root: &Path, state: &TidyState, batch_id: &str) -> Result<(), String> {
    let kept = |e: rusqlite::Error| format!("the check could not be read: {e}");
    let Some(mut scan) = db.tidy_scan().map_err(kept)? else {
        return Ok(());
    };
    let mut folders = BTreeSet::new();
    for (change, _) in db.edit_changes(batch_id).map_err(kept)? {
        if let Change::Move { from, .. } = &change {
            folders.insert(parent_of(from));
        }
        folders.insert(change.folder());
    }
    for folder in &folders {
        read::folder(db, root, folder, || true)?;
    }
    // A check that is running lists them itself, once it has read everything.
    if state.is_running() {
        return Ok(());
    }
    scan.files = db.tidy_track_count().map_err(kept)?;
    analyse::list(db, state, &scan, || false).map(|_| ())
}
