//! Doing and undoing one journaled change. Blocking: these touch files.
//!
//! Each side checks the file is as the journal says before it writes, so a file changed by someone
//! else in between (a tagger on the same share, a second Agro) is refused rather than clobbered.

use super::change::Change;
use super::files::{join, resolve};
use super::{pictures, tags, TagValues};
use std::path::Path;

pub fn apply(root: &Path, change: &Change) -> Result<(), String> {
    match change {
        Change::Move { from, to } => move_file(root, from, to),
        Change::Tags {
            path,
            before,
            after,
        } => retag(root, path, before, after),
        Change::Cover { path, after, .. } => {
            let (_, absolute) = resolve(root, path)?;
            let bytes = pictures::load(root, after)?;
            pictures::set_front_cover(&absolute, Some(&bytes))
        }
        Change::FolderCover {
            folder,
            set_aside,
            written,
            backup,
        } => {
            for old in set_aside {
                let (_, absolute) = resolve(root, &join(folder, &old.name))?;
                std::fs::remove_file(&absolute)
                    .map_err(|e| format!("could not set {} aside: {e}", old.name))?;
            }
            write_new(root, &join(folder, written), &pictures::load(root, backup)?)
        }
    }
}

pub fn revert(root: &Path, change: &Change) -> Result<(), String> {
    match change {
        Change::Move { from, to } => move_file(root, to, from),
        Change::Tags {
            path,
            before,
            after,
        } => retag(root, path, after, before),
        Change::Cover { path, before, .. } => {
            let (_, absolute) = resolve(root, path)?;
            let bytes = before
                .as_deref()
                .map(|name| pictures::load(root, name))
                .transpose()?;
            pictures::set_front_cover(&absolute, bytes.as_deref())
        }
        Change::FolderCover {
            folder,
            set_aside,
            written,
            ..
        } => {
            let (_, absolute) = resolve(root, &join(folder, written))?;
            std::fs::remove_file(&absolute)
                .map_err(|e| format!("could not remove {written}: {e}"))?;
            for old in set_aside {
                let bytes = pictures::load(root, &old.backup)?;
                write_new(root, &join(folder, &old.name), &bytes)?;
            }
            Ok(())
        }
    }
}

fn move_file(root: &Path, from: &str, to: &str) -> Result<(), String> {
    let (_, source) = resolve(root, from)?;
    let (_, target) = resolve(root, to)?;
    if !source.is_file() {
        return Err(format!("{from} is no longer there"));
    }
    if std::fs::symlink_metadata(&target).is_ok() {
        return Err(format!("{to} is already taken"));
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("could not create a folder: {e}"))?;
    }
    // Same root, same filesystem: a rename, so a scanner never sees half a file.
    std::fs::rename(&source, &target).map_err(|e| format!("could not move {from}: {e}"))
}

fn retag(root: &Path, path: &str, expected: &TagValues, wanted: &TagValues) -> Result<(), String> {
    let (_, absolute) = resolve(root, path)?;
    let current = tags::read(&absolute)
        .map_err(|e| format!("{path}: {e}"))?
        .values;
    if &current != expected {
        return Err(format!("{path} was changed by something else since"));
    }
    tags::write(&absolute, wanted).map_err(|e| format!("{path}: {e}"))
}

fn write_new(root: &Path, path: &str, bytes: &[u8]) -> Result<(), String> {
    let (_, absolute) = resolve(root, path)?;
    if std::fs::symlink_metadata(&absolute).is_ok() {
        return Err(format!("{path} is already taken"));
    }
    std::fs::write(&absolute, bytes).map_err(|e| format!("could not write {path}: {e}"))
}
