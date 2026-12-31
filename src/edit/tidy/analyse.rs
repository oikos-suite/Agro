//! Going through what was read and writing the list of problems.
//!
//! Albums that are split over several folders come first, then each folder's albums, then songs
//! held twice. Only one album, folder or song is in memory at a time.

use super::finding::{Entry, EntryKind, Example, Finding, FindingKind, Found};
use super::state::TidyState;
use super::{album, duplicates, split};
use crate::db::tidy::TidyScan;
use crate::db::Db;
use crate::edit::{change::parent_of, TagPatch};
use crate::lock::LockExt;
use sha2::{Digest, Sha256};
use std::collections::HashSet;

/// Problems written at once.
const WRITE_EVERY: usize = 200;
/// How many of a problem's files are shown on its card.
const EXAMPLES: usize = 6;

/// The list being written.
struct List<'a> {
    db: &'a Db,
    run: i64,
    waiting: Vec<Found>,
}

impl List<'_> {
    fn add(&mut self, found: impl IntoIterator<Item = Found>) -> rusqlite::Result<()> {
        self.waiting.extend(found);
        if self.waiting.len() < WRITE_EVERY {
            return Ok(());
        }
        self.write()
    }

    fn write(&mut self) -> rusqlite::Result<()> {
        self.db.add_tidy_findings(self.run, &self.waiting)?;
        self.waiting.clear();
        Ok(())
    }
}

/// Lists every problem anew and shows the new list. `false` when it was stopped, which leaves the
/// one before it in place.
pub fn list(
    db: &Db,
    state: &TidyState,
    scan: &TidyScan,
    stopped: impl Fn() -> bool,
) -> Result<bool, String> {
    let _one_at_a_time = state.listing.lock_recover();
    write(db, scan, stopped).map_err(|e| format!("the list of problems could not be written: {e}"))
}

fn write(db: &Db, scan: &TidyScan, stopped: impl Fn() -> bool) -> rusqlite::Result<bool> {
    let mut list = List {
        db,
        run: db.begin_tidy_run()?,
        waiting: Vec::new(),
    };
    // Albums already reported as split over several folders, not to be reported again in each.
    let mut joined = HashSet::new();
    for key in db.tidy_split_albums()? {
        if stopped() {
            return Ok(false);
        }
        if let Some(found) = split::across_folders(&key, &db.tidy_album(&key)?) {
            joined.insert(key);
            list.add([found])?;
        }
    }
    for folder in db.tidy_folders()? {
        if stopped() {
            return Ok(false);
        }
        let entries = db.tidy_folder(&folder)?;
        list.add(unreadable(&entries))?;
        let covered = album::is_disc(&folder)
            && (db.tidy_folder(&parent_of(&folder))?.iter()).any(|e| e.kind == EntryKind::Image);
        list.add(album::problems(&folder, &entries, &joined, covered))?;
    }
    for key in db.tidy_repeated_songs()? {
        if stopped() {
            return Ok(false);
        }
        list.add(duplicates::problems(&key, db.tidy_song(&key)?))?;
    }
    list.write()?;
    db.finish_tidy_run(list.run, scan)?;
    Ok(true)
}

fn unreadable(entries: &[Entry]) -> Vec<Found> {
    entries
        .iter()
        .filter(|entry| entry.error.is_some())
        .map(|entry| {
            let mut finding = blank(FindingKind::Unreadable, &entry.path, &entry.folder);
            finding.examples = examples([entry]);
            finding.files = usize::from(entry.kind == EntryKind::Track);
            finding.error = entry.error.clone();
            Found {
                finding,
                edits: Vec::new(),
            }
        })
        .collect()
}

/// A problem with nothing said about it yet. `about` is what makes it this one and no other: the
/// same problem gets the same id at every check.
pub fn blank(kind: FindingKind, about: &str, folder: &str) -> Finding {
    let mut hasher = Sha256::new();
    hasher.update(kind.as_str().as_bytes());
    hasher.update([0]);
    hasher.update(about.as_bytes());
    Finding {
        id: hex::encode(hasher.finalize())[..24].to_string(),
        kind,
        folder: folder.to_string(),
        title: None,
        album: None,
        album_artist: None,
        files: 0,
        songs: 0,
        examples: Vec::new(),
        spellings: Vec::new(),
        copies: Vec::new(),
        cover_px: None,
        error: None,
        fix: None::<TagPatch>,
        cover_key: None,
    }
}

pub fn examples<'a>(entries: impl IntoIterator<Item = &'a Entry>) -> Vec<Example> {
    entries
        .into_iter()
        .take(EXAMPLES)
        .map(|entry| Example {
            path: entry.path.clone(),
            track_no: None,
        })
        .collect()
}
