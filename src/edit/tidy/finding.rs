//! What a check of the library reads from each file, and the problems it reports.

use crate::edit::{FileEdit, TagPatch, TagValues};
use serde::{Deserialize, Serialize};

/// A cover smaller than this on its shorter side is reported.
///
/// A phone's player shows the cover about 1000 pixels wide, so anything under 500 is drawn at more
/// than twice its size and looks soft. The common sizes above it (500, 600, 1200) are left alone:
/// what this catches is the 200 and 300 pixel pictures of older rips.
pub const SMALL_COVER: u32 = 500;

/// The kinds of problem, in the order they are gone through: what changes how the library is laid
/// out first, then what is missing from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub enum FindingKind {
    /// One album that shows as several, because its files spell it or its artist differently.
    SplitAlbum,
    /// The same recording more than once.
    Duplicate,
    MissingCover,
    SmallCover,
    MissingAlbumArtist,
    MissingTrackNumber,
    MissingYear,
    MissingGenre,
    /// A file or a folder that could not be read.
    Unreadable,
}

impl FindingKind {
    pub const ALL: [FindingKind; 9] = [
        FindingKind::SplitAlbum,
        FindingKind::Duplicate,
        FindingKind::MissingCover,
        FindingKind::SmallCover,
        FindingKind::MissingAlbumArtist,
        FindingKind::MissingTrackNumber,
        FindingKind::MissingYear,
        FindingKind::MissingGenre,
        FindingKind::Unreadable,
    ];

    /// As it is stored and as the dashboard names it.
    pub fn as_str(self) -> &'static str {
        match self {
            FindingKind::SplitAlbum => "splitAlbum",
            FindingKind::Duplicate => "duplicate",
            FindingKind::MissingCover => "missingCover",
            FindingKind::SmallCover => "smallCover",
            FindingKind::MissingAlbumArtist => "missingAlbumArtist",
            FindingKind::MissingTrackNumber => "missingTrackNumber",
            FindingKind::MissingYear => "missingYear",
            FindingKind::MissingGenre => "missingGenre",
            FindingKind::Unreadable => "unreadable",
        }
    }
}

/// One way the files of a split album name it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Spelling {
    pub album_artist: String,
    pub album: String,
    pub songs: usize,
}

/// One of the files holding the same recording.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct SongCopy {
    pub path: String,
    pub album: Option<String>,
    /// Kilobits per second.
    pub bitrate: Option<u32>,
    pub size: u64,
    pub duration_ms: u64,
}

/// One file of a finding, and the number it would be given when that is what is missing.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Example {
    pub path: String,
    pub track_no: Option<u32>,
}

/// One problem, as the dashboard shows it. The words are the dashboard's: this holds what they say.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// The same problem keeps its id from one check to the next.
    pub id: String,
    pub kind: FindingKind,
    /// The folder to open in the editor, relative to the library root.
    pub folder: String,
    /// For a duplicate, the song's title.
    pub title: Option<String>,
    pub album: Option<String>,
    /// Whom the album is filed under; for a duplicate, the song's artist.
    pub album_artist: Option<String>,
    /// How many files the problem is in.
    pub files: usize,
    /// How many songs the album has.
    pub songs: usize,
    /// The first few of those files.
    pub examples: Vec<Example>,
    /// For a split album, every way it is named, the commonest first.
    pub spellings: Vec<Spelling>,
    /// For a duplicate, the files side by side.
    pub copies: Vec<SongCopy>,
    /// For a small cover, its shorter side in pixels.
    pub cover_px: Option<u32>,
    /// For a file that could not be read, why.
    pub error: Option<String>,
    /// What the suggested fix writes, when the files themselves say what is right. Absent for a
    /// problem that needs a person.
    pub fix: Option<TagPatch>,
    /// Where the album's cover can be fetched, when the library index has one.
    #[serde(default)]
    pub cover_key: Option<String>,
}

/// A problem with the edits its fix is made of, which stay on the server until they are asked for.
pub struct Found {
    pub finding: Finding,
    pub edits: Vec<FileEdit>,
}

/// What one entry of the library folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    Track,
    /// A cover image beside the tracks.
    Image,
    /// A folder that could not be listed.
    Folder,
}

impl EntryKind {
    pub fn as_str(self) -> &'static str {
        match self {
            EntryKind::Track => "track",
            EntryKind::Image => "image",
            EntryKind::Folder => "folder",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        [EntryKind::Track, EntryKind::Image, EntryKind::Folder]
            .into_iter()
            .find(|kind| kind.as_str() == name)
    }
}

/// What a check keeps of a file it read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Facts {
    pub tags: TagValues,
    pub duration_ms: u64,
    pub bitrate: Option<u32>,
    pub has_cover: bool,
    /// The cover's shorter side, for a picture whose size could be read.
    pub cover_px: Option<u32>,
}

/// One file as it was read, with the size and time it had then.
#[derive(Clone, Debug)]
pub struct Entry {
    pub path: String,
    pub folder: String,
    pub kind: EntryKind,
    pub size: u64,
    /// Nanoseconds since 1970.
    pub modified: i64,
    pub error: Option<String>,
    pub facts: Facts,
}

impl Entry {
    /// The file's name without its folder.
    pub fn name(&self) -> &str {
        self.path.rsplit('/').next().unwrap_or(&self.path)
    }

    /// Whom a music server files the song under: the album artist, or the artist without one.
    pub fn filed_under(&self) -> &str {
        let tags = &self.facts.tags;
        tags.album_artist
            .as_deref()
            .or(tags.artist.as_deref())
            .unwrap_or_default()
    }
}
