//! Reading one folder: its tracks' tags, their covers, and the cover image beside them.

use super::finding::{Entry, EntryKind, Facts};
use super::keys::{self, Keys};
use crate::db::Db;
use crate::edit::{cover, files, tags};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::{Picture, PictureInformation, PictureType};
use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::time::UNIX_EPOCH;

/// A picture says its size near its start. One that has not by here is left unmeasured.
const IMAGE_HEAD: u64 = 256 * 1024;

/// What one folder came to.
pub struct FolderRead {
    pub folders: Vec<String>,
    /// The folder's first track, to try writing on.
    pub first_track: Option<String>,
}

/// Reads whatever changed in `folder` since it was last read, and remembers it. `each_track` is
/// called after every track, and stops the reading by answering false.
pub fn folder(
    db: &Db,
    root: &Path,
    folder: &str,
    mut each_track: impl FnMut() -> bool,
) -> Result<FolderRead, String> {
    let journal = |e: rusqlite::Error| format!("the check could not be recorded: {e}");
    let mut known: HashMap<String, Entry> = db
        .tidy_folder(folder)
        .map_err(journal)?
        .into_iter()
        .map(|entry| (entry.path.clone(), entry))
        .collect();
    let listing = match files::list(root, folder) {
        Ok(listing) => listing,
        // The root itself is the whole library: without it there is nothing to say.
        Err(error) if folder.is_empty() => return Err(error),
        Err(error) => {
            let gone: Vec<String> = known.into_keys().filter(|path| path != folder).collect();
            // A folder a batch emptied is not one that cannot be read.
            let row = root
                .join(folder)
                .exists()
                .then(|| (unlisted(folder, error), Keys::default()));
            db.save_tidy_folder(row.as_slice(), &gone)
                .map_err(journal)?;
            return Ok(FolderRead {
                folders: Vec::new(),
                first_track: None,
            });
        }
    };
    let images = listing.others.iter().filter(|name| cover::is_beside(name));
    let named = (images.map(|name| (name, EntryKind::Image)))
        .chain(listing.audio.iter().map(|name| (name, EntryKind::Track)));
    let mut read = Vec::new();
    let mut stopped = false;
    for (name, kind) in named {
        let path = files::join(folder, name);
        let absolute = root.join(&path);
        let (size, modified) = stamp(&absolute);
        let before = known.remove(&path);
        // A file that could not be read is tried again: being let in does not change its time.
        let unchanged = before.is_some_and(|b| {
            b.error.is_none() && b.kind == kind && (b.size, b.modified) == (size, modified)
        });
        if !unchanged {
            let (facts, error) = match kind {
                EntryKind::Track => match track(&absolute) {
                    Ok(facts) => (facts, None),
                    Err(error) => (Facts::default(), Some(error)),
                },
                _ => (image(&absolute), None),
            };
            let entry = Entry {
                path,
                folder: folder.to_string(),
                kind,
                size,
                modified,
                error,
                facts,
            };
            let keys = keys::of(&entry);
            read.push((entry, keys));
        }
        if kind == EntryKind::Track && !each_track() {
            stopped = true;
            break;
        }
    }
    // Stopped halfway, what is left in `known` has not been looked for, so none of it is gone.
    let gone: Vec<String> = match stopped {
        true => Vec::new(),
        false => known.into_keys().collect(),
    };
    if !read.is_empty() || !gone.is_empty() {
        db.save_tidy_folder(&read, &gone).map_err(journal)?;
    }
    Ok(FolderRead {
        first_track: listing.audio.first().map(|name| files::join(folder, name)),
        folders: listing.folders,
    })
}

fn unlisted(folder: &str, error: String) -> Entry {
    Entry {
        path: folder.to_string(),
        folder: folder.to_string(),
        kind: EntryKind::Folder,
        size: 0,
        modified: 0,
        error: Some(error),
        facts: Facts::default(),
    }
}

/// A file's size and time, which say whether it is still the one that was read. Zero for a file
/// that cannot be looked at.
pub fn stamp(path: &Path) -> (u64, i64) {
    let Ok(meta) = std::fs::symlink_metadata(path) else {
        return (0, 0);
    };
    let modified = meta
        .modified()
        .ok()
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |at| at.as_nanos() as i64);
    (meta.len(), modified)
}

fn track(path: &Path) -> Result<Facts, String> {
    let tagged = lofty::read_from_path(path).map_err(|e| format!("unreadable tags: {e}"))?;
    let properties = tagged.properties();
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());
    let picture = tag.and_then(|tag| {
        let pictures = tag.pictures();
        pictures
            .iter()
            .find(|p| p.pic_type() == PictureType::CoverFront)
            .or(pictures.first())
    });
    Ok(Facts {
        tags: tag.map(tags::values_of).unwrap_or_default(),
        duration_ms: properties.duration().as_millis() as u64,
        bitrate: properties
            .audio_bitrate()
            .or(properties.overall_bitrate())
            .filter(|kbps| *kbps > 0),
        has_cover: picture.is_some(),
        cover_px: picture.map(Picture::data).and_then(shorter_side),
    })
}

fn image(path: &Path) -> Facts {
    let mut head = Vec::new();
    let opened = std::fs::File::open(path)
        .and_then(|file| file.take(IMAGE_HEAD).read_to_end(&mut head))
        .is_ok();
    Facts {
        has_cover: opened,
        cover_px: shorter_side(&head),
        ..Default::default()
    }
}

/// `None` for a picture that is neither JPEG nor PNG, or does not say its size.
fn shorter_side(bytes: &[u8]) -> Option<u32> {
    let size = PictureInformation::from_png(bytes)
        .or_else(|_| PictureInformation::from_jpeg(bytes))
        .ok()?;
    Some(size.width.min(size.height)).filter(|px| *px > 0)
}
