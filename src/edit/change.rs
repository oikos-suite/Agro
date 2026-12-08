//! One step of a batch, as journaled: enough to do it, and enough to undo it.

use super::TagValues;
use serde::{Deserialize, Serialize};

/// A cover image file that sat beside an album's tracks and was set aside for a new one.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SetAside {
    /// The file's name inside the folder, such as `folder.jpg`.
    pub name: String,
    /// Where its bytes are kept, in `.agro-edits`.
    pub backup: String,
}

/// Paths are relative to the library root, with `/` between segments.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
// `Tags` carries two sets of tags where `Move` carries two paths. Boxing them to even that out
// would buy nothing for a list that holds at most a few thousand.
#[allow(clippy::large_enum_variant)]
pub enum Change {
    /// A file moved to the place its tags name. Lyrics and album files follow their tracks.
    Move { from: String, to: String },
    /// A file's tags rewritten. `path` is where the file is once the batch's moves are done.
    Tags {
        path: String,
        before: TagValues,
        after: TagValues,
    },
    /// The front cover embedded in a file. Covers are named by where their bytes are kept.
    Cover {
        path: String,
        before: Option<String>,
        after: String,
    },
    /// The cover image beside an album's tracks, which most servers show before an embedded one.
    FolderCover {
        folder: String,
        set_aside: Vec<SetAside>,
        written: String,
        backup: String,
    },
}

impl Change {
    /// Moves go first, then a rescan, then everything else: see [`super::hook::rescan`].
    pub fn is_move(&self) -> bool {
        matches!(self, Change::Move { .. })
    }

    /// The folder the change happens in, to point the rescan hook at.
    pub fn folder(&self) -> String {
        let path = match self {
            Change::Move { to, .. } => to,
            Change::Tags { path, .. } | Change::Cover { path, .. } => path,
            Change::FolderCover { folder, .. } => return folder.clone(),
        };
        parent_of(path)
    }
}

/// `Artist/Album` for `Artist/Album/01 - Song.flac`; empty for a file at the root.
pub fn parent_of(path: &str) -> String {
    path.rsplit_once('/')
        .map(|(parent, _)| parent.to_string())
        .unwrap_or_default()
}
