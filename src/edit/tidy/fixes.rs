//! Turning the problems a person accepted into the requests that fix them.
//!
//! They go through the editor like any other: previewed, journaled, applied and undone by
//! [`crate::edit::preview_batch`] and [`crate::edit::apply_batch`].

use super::finding::FindingKind;
use super::read;
use crate::db::Db;
use crate::edit::{files, EditRequest, FileEdit, TagPatch};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::path::Path;

/// Files in one request. Each carries the tags it is expected to have, and a request of this many
/// stays under the server's limit for a JSON body.
const PER_REQUEST: usize = 1000;

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct Accepted {
    /// Problems accepted one by one.
    #[serde(default)]
    pub ids: Vec<String>,
    /// Kinds accepted as a whole: every problem of theirs that has a suggested fix.
    #[serde(default)]
    pub kinds: Vec<FindingKind>,
    /// Problems to leave alone, whatever `kinds` says.
    #[serde(default)]
    pub except: Vec<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct Fixes {
    /// To preview and apply in this order. More than one when they touch many files.
    pub requests: Vec<EditRequest>,
    /// Files that changed since they were checked. Nothing in the requests touches them.
    pub changed: Vec<String>,
}

pub fn gather(db: &Db, root: &Path, accepted: &Accepted) -> Result<Fixes, String> {
    let read = |e: rusqlite::Error| format!("the list of problems could not be read: {e}");
    let except: HashSet<&str> = accepted.except.iter().map(String::as_str).collect();
    let mut ids = accepted.ids.clone();
    for kind in &accepted.kinds {
        ids.extend(db.tidy_fixable_ids(kind.as_str()).map_err(read)?);
    }
    let mut taken = HashSet::new();
    let mut edits: BTreeMap<String, FileEdit> = BTreeMap::new();
    for id in ids {
        if except.contains(id.as_str()) || !taken.insert(id.clone()) {
            continue;
        }
        // A problem that is no longer listed was fixed some other way.
        for edit in db.tidy_fix(&id).map_err(read)?.unwrap_or_default() {
            match edits.get_mut(&edit.path) {
                Some(earlier) => earlier.tags = both(&earlier.tags, &edit.tags),
                None => {
                    edits.insert(edit.path.clone(), edit);
                }
            }
        }
    }
    let mut changed = Vec::new();
    let mut fresh = Vec::new();
    for (path, edit) in edits {
        match is_as_read(db, root, &path).map_err(read)? {
            true => fresh.push(edit),
            false => changed.push(path),
        }
    }
    let mut requests = Vec::new();
    while !fresh.is_empty() {
        let rest = fresh.split_off(fresh.len().min(PER_REQUEST));
        requests.push(EditRequest {
            label: None,
            files: std::mem::replace(&mut fresh, rest),
            organize: false,
        });
    }
    Ok(Fixes { requests, changed })
}

/// Whether the file still has the size and time it had when the check read it.
fn is_as_read(db: &Db, root: &Path, path: &str) -> rusqlite::Result<bool> {
    let Ok((_, absolute)) = files::existing_audio(root, path) else {
        return Ok(false);
    };
    let then = db
        .tidy_file(path)?
        .map(|entry| (entry.size, entry.modified));
    Ok(then == Some(read::stamp(&absolute)))
}

/// Two fixes of one file. No two kinds of problem write the same tag.
fn both(one: &TagPatch, other: &TagPatch) -> TagPatch {
    TagPatch {
        title: one.title.clone().or(other.title.clone()),
        artist: one.artist.clone().or(other.artist.clone()),
        album: one.album.clone().or(other.album.clone()),
        album_artist: one.album_artist.clone().or(other.album_artist.clone()),
        track_no: one.track_no.or(other.track_no),
        disc_no: one.disc_no.or(other.disc_no),
        year: one.year.or(other.year),
        genre: one.genre.clone().or(other.genre.clone()),
    }
}
