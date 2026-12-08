//! Front covers: the one embedded in a file, the one beside it, and the copies kept for undo.
//!
//! A cover that is replaced is not thrown away. Its bytes go to `.agro-edits/` under the library
//! root, named by their SHA-256, so undo can put back exactly what was there and an album's twelve
//! identical covers cost one file. Dot-prefixed, like `.covers`, so a scanner ignores it.

use lofty::picture::{MimeType, Picture, PictureType};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// Ceiling on a cover sent to the editor. Matches what an upload's embedded cover may be.
pub const MAX_COVER_BYTES: usize = 8 * 1024 * 1024;

const BACKUP_DIR: &str = ".agro-edits";

/// JPEG or PNG, by their first bytes. Nothing else is accepted as a new cover: those two are what
/// every player and scanner reads.
pub fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("jpg")
    } else if bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some("png")
    } else {
        None
    }
}

/// The picture a file marks as its front cover, if it has one.
pub fn front_cover(path: &Path) -> Result<Option<Vec<u8>>, String> {
    use lofty::file::TaggedFileExt;
    let tagged = lofty::read_from_path(path).map_err(|e| format!("unreadable tags: {e}"))?;
    Ok(tagged
        .primary_tag()
        .and_then(|tag| {
            tag.pictures()
                .iter()
                .find(|p| p.pic_type() == PictureType::CoverFront)
        })
        .map(|p| p.data().to_vec()))
}

/// Replaces the file's front cover with `bytes`, or removes it for `None`.
pub fn set_front_cover(path: &Path, bytes: Option<&[u8]>) -> Result<(), String> {
    let picture = match bytes {
        None => None,
        Some(bytes) => {
            // Restoring an old cover takes whatever format it was in; lofty reads the mime type.
            let read = Picture::from_reader(&mut &bytes[..])
                .map_err(|e| format!("not a picture lofty can embed: {e}"))?;
            let mime = read.mime_type().cloned().unwrap_or(MimeType::Jpeg);
            Some(Picture::new_unchecked(
                PictureType::CoverFront,
                Some(mime),
                None,
                bytes.to_vec(),
            ))
        }
    };
    super::tags::rewrite(path, |tag| {
        tag.remove_picture_type(PictureType::CoverFront);
        if let Some(picture) = picture {
            tag.push_picture(picture);
        }
    })
}

/// Keeps `bytes` for undo and returns the name to find them by.
pub fn stash(root: &Path, bytes: &[u8]) -> Result<String, String> {
    let name = format!(
        "{}.{}",
        hex::encode(Sha256::digest(bytes)),
        sniff(bytes).unwrap_or("bin")
    );
    let dir = root.join(BACKUP_DIR);
    std::fs::create_dir_all(&dir).map_err(|e| format!("could not create {BACKUP_DIR}: {e}"))?;
    let path = dir.join(&name);
    if !path.exists() {
        std::fs::write(&path, bytes).map_err(|e| format!("could not keep a backup: {e}"))?;
    }
    Ok(name)
}

/// The bytes kept under `name` by [`stash`].
pub fn load(root: &Path, name: &str) -> Result<Vec<u8>, String> {
    std::fs::read(backup_path(root, name)?).map_err(|e| format!("backup {name} is gone: {e}"))
}

/// Names come from the journal, which only [`stash`] writes, but a name is still checked before it
/// is joined onto a path: 64 hex digits, a dot, a short extension.
fn backup_path(root: &Path, name: &str) -> Result<PathBuf, String> {
    let valid = name.split_once('.').is_some_and(|(hash, ext)| {
        hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
            && matches!(ext, "jpg" | "png" | "bin")
    });
    if !valid {
        return Err(format!("not a backup name: {name}"));
    }
    Ok(root.join(BACKUP_DIR).join(name))
}
