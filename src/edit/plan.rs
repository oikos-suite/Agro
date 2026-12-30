//! Turning a request into the exact list of changes, before anything is touched.

use super::change::{parent_of, Change};
use super::files::{self, Claims};
use super::{tags, TagPatch, TagValues};
use crate::storage::{self, Filing};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;

/// More than any album or box set; a batch larger than this is a mistake, or a whole library.
pub const MAX_FILES: usize = 2000;

#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EditRequest {
    /// Shown in the history, such as "Fix album title".
    pub label: Option<String>,
    pub files: Vec<FileEdit>,
    /// Move each file to the place its new tags name: `Album Artist/Album/01 - Title.flac`.
    #[serde(default)]
    pub organize: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FileEdit {
    /// Relative to the library root, as the folder listing gives it.
    pub path: String,
    #[serde(default)]
    pub tags: TagPatch,
    /// The tags the file had when this edit was thought of. When given, a file that has others
    /// now refuses the batch instead of being fixed for a problem it may no longer have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<TagValues>,
}

/// The changes `request` makes, moves first. Blocking: it reads every file's tags.
pub fn plan(root: &Path, request: &EditRequest) -> Result<Vec<Change>, String> {
    if request.files.is_empty() {
        return Err("the batch names no files".to_string());
    }
    if request.files.len() > MAX_FILES {
        return Err(format!("a batch holds at most {MAX_FILES} files"));
    }
    let mut claims = Claims::default();
    let mut seen = HashSet::new();
    let mut moves = Vec::new();
    let mut retags = Vec::new();
    for edit in &request.files {
        let (relative, absolute) = files::existing_audio(root, &edit.path)?;
        if !seen.insert(relative.clone()) {
            return Err(format!("{relative} is in the batch twice"));
        }
        let before = tags::read(&absolute)
            .map_err(|e| format!("{relative}: {e}"))?
            .values;
        if edit.seen.as_ref().is_some_and(|seen| *seen != before) {
            return Err(format!("{relative} was changed by something else since"));
        }
        let after = edit.tags.apply_to(&before);
        let mut path = relative.clone();
        if request.organize {
            let shelf = shelf_for(&after, &absolute).map_err(|e| format!("{relative}: {e}"))?;
            if shelf != relative {
                let to = claims.claim(root, &shelf)?;
                let lyrics = files::lyrics_move(root, &relative, &to, &mut claims)?;
                moves.push(Change::Move {
                    from: relative.clone(),
                    to: to.clone(),
                });
                moves.extend(lyrics);
                path = to;
            }
        }
        if after != before {
            retags.push(Change::Tags {
                path,
                before,
                after,
            });
        }
    }
    let followers = album_files_moves(root, &moves, &mut claims)?;
    moves.extend(followers);
    moves.extend(retags);
    Ok(moves)
}

/// Where a file with these tags belongs. Refuses rather than filing under "Unknown Artist".
fn shelf_for(values: &TagValues, absolute: &Path) -> Result<String, String> {
    let artist = values
        .album_artist
        .as_deref()
        .or(values.artist.as_deref())
        .ok_or("has no artist, so it has no place to be filed under")?;
    let title = values
        .title
        .as_deref()
        .ok_or("has no title, so it has no name to be filed under")?;
    let extension = absolute
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let relative = storage::relative_path(&Filing {
        album_artist: Some(artist),
        artist,
        album: values.album.as_deref(),
        title,
        track_no: values.track_no,
        extension: &extension,
    });
    Ok(files::to_slash(&relative))
}

/// When every track of a folder moves to one new folder, its cover and booklet go with them.
fn album_files_moves(
    root: &Path,
    moves: &[Change],
    claims: &mut Claims,
) -> Result<Vec<Change>, String> {
    let mut moving = HashSet::new();
    let mut destinations: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for change in moves {
        if let Change::Move { from, to } = change {
            moving.insert(from.as_str());
            destinations
                .entry(parent_of(from))
                .or_default()
                .insert(parent_of(to));
        }
    }
    let mut followers = Vec::new();
    for (folder, targets) in destinations {
        let [target] = &targets.into_iter().collect::<Vec<_>>()[..] else {
            continue;
        };
        let listing = files::list(root, &folder)?;
        let every_track_moves = listing
            .audio
            .iter()
            .all(|name| moving.contains(files::join(&folder, name).as_str()));
        if !every_track_moves || *target == folder {
            continue;
        }
        for name in listing.others {
            let from = files::join(&folder, &name);
            if moving.contains(from.as_str()) {
                continue;
            }
            let to = claims.claim(root, &files::join(target, &name))?;
            followers.push(Change::Move { from, to });
        }
    }
    Ok(followers)
}
