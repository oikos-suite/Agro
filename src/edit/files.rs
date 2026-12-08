//! Paths under the library root: checking the ones a request names, and finding free ones.

use super::change::{parent_of, Change};
use crate::storage;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// What the editor treats as a track. The formats lofty can tag, minus the ones nobody files music
/// in.
const AUDIO: &[&str] = &[
    "flac", "mp3", "m4a", "mp4", "aac", "ogg", "oga", "opus", "wav", "aiff", "aif", "ape", "wv",
    "mpc", "spx",
];

pub fn is_audio(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| AUDIO.contains(&ext.to_lowercase().as_str()))
}

/// `Artist/Album` style, whatever the platform's separator.
pub fn to_slash(path: &Path) -> String {
    path.components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

pub fn join(folder: &str, name: &str) -> String {
    if folder.is_empty() {
        name.to_string()
    } else {
        format!("{folder}/{name}")
    }
}

/// A path a client sent, checked: relative, no `..`, nothing hidden (which keeps `.covers` and
/// `.agro-edits` out of reach), and inside the root. Empty means the root itself.
pub fn resolve(root: &Path, relative: &str) -> Result<(String, PathBuf), String> {
    let trimmed = relative.trim().trim_matches('/');
    if trimmed.is_empty() {
        return Ok((String::new(), root.to_path_buf()));
    }
    if trimmed
        .split('/')
        .any(|s| s.is_empty() || s.starts_with('.'))
    {
        return Err(format!("not a library path: {trimmed}"));
    }
    let absolute = storage::resolve_within(root, Path::new(trimmed))?;
    Ok((trimmed.to_string(), absolute))
}

/// A track that exists, as its checked relative and absolute paths.
pub fn existing_audio(root: &Path, relative: &str) -> Result<(String, PathBuf), String> {
    let (relative, absolute) = resolve(root, relative)?;
    if !is_audio(&relative) {
        return Err(format!("{relative} is not an audio file"));
    }
    // A symlink could point out of the root; only plain files are edited.
    match std::fs::symlink_metadata(&absolute) {
        Ok(meta) if meta.is_file() => Ok((relative, absolute)),
        Ok(_) => Err(format!("{relative} is not a plain file")),
        Err(_) => Err(format!("{relative} does not exist")),
    }
}

/// A folder's entries, sorted, hidden ones and symlinks left out.
#[derive(Default)]
pub struct Listing {
    pub folders: Vec<String>,
    pub audio: Vec<String>,
    pub others: Vec<String>,
}

pub fn list(root: &Path, folder: &str) -> Result<Listing, String> {
    let (relative, absolute) = resolve(root, folder)?;
    let entries =
        std::fs::read_dir(&absolute).map_err(|e| format!("cannot read {relative:?}: {e}"))?;
    let mut listing = Listing::default();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if name.starts_with('.') || kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            listing.folders.push(name);
        } else if is_audio(&name) {
            listing.audio.push(name);
        } else if kind.is_file() {
            listing.others.push(name);
        }
    }
    listing.folders.sort();
    listing.audio.sort();
    listing.others.sort();
    Ok(listing)
}

/// Destinations already promised to an earlier change of the same batch.
#[derive(Default)]
pub struct Claims(HashSet<String>);

impl Claims {
    /// `wanted`, or `wanted (2)`, `(3)`… if that name is taken on disk or by this batch.
    pub fn claim(&mut self, root: &Path, wanted: &str) -> Result<String, String> {
        let (stem, extension) = match wanted.rsplit_once('.') {
            Some((stem, ext)) if !ext.contains('/') => (stem, format!(".{ext}")),
            _ => (wanted, String::new()),
        };
        for n in 1..1000 {
            let candidate = match n {
                1 => wanted.to_string(),
                _ => format!("{stem} ({n}){extension}"),
            };
            let (_, absolute) = resolve(root, &candidate)?;
            if !self.0.contains(&candidate) && std::fs::symlink_metadata(&absolute).is_err() {
                self.0.insert(candidate.clone());
                return Ok(candidate);
            }
        }
        Err(format!("no free name for {wanted}"))
    }
}

/// `Song.lrc` beside `Song.flac` follows it, renamed to match.
pub fn lyrics_move(
    root: &Path,
    from: &str,
    to: &str,
    claims: &mut Claims,
) -> Result<Option<Change>, String> {
    let lyrics = |path: &str| {
        let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
        format!("{stem}.lrc")
    };
    let from_lrc = lyrics(from);
    let (_, absolute) = resolve(root, &from_lrc)?;
    if !absolute.is_file() {
        return Ok(None);
    }
    let to_lrc = claims.claim(root, &lyrics(to))?;
    Ok(Some(Change::Move {
        from: from_lrc,
        to: to_lrc,
    }))
}

/// Removes `folder` and then its parents while they are empty, stopping at the root.
pub fn prune_empty(root: &Path, folder: &str) {
    let mut current = folder.to_string();
    while !current.is_empty() {
        let Ok((_, absolute)) = resolve(root, &current) else {
            return;
        };
        // `remove_dir` refuses a folder with anything in it, which is the whole check.
        if std::fs::remove_dir(&absolute).is_err() {
            return;
        }
        current = parent_of(&current);
    }
}
