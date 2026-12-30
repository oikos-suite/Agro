//! The tags the editor reads and writes, and the lofty calls that do it.
//!
//! Only these eight fields are ever touched. Everything else a file carries (MusicBrainz ids,
//! ReplayGain, lyrics, comments) is left exactly as it was, because the editor has no business
//! changing what it does not show.

use lofty::config::WriteOptions;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::tag::{Accessor, ItemKey, Tag};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// A file's editable tags as they stand. `None` is a tag the file does not have.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TagValues {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub track_no: Option<u32>,
    pub disc_no: Option<u32>,
    pub year: Option<u32>,
    pub genre: Option<String>,
}

/// A change to some of a file's tags. A field left out stays as it is; an empty string, or 0 for a
/// number, removes the tag.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TagPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album_artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track_no: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disc_no: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
}

fn text(patch: &Option<String>, current: &Option<String>) -> Option<String> {
    match patch {
        None => current.clone(),
        Some(value) => Some(value.trim().to_string()).filter(|v| !v.is_empty()),
    }
}

fn number(patch: Option<u32>, current: Option<u32>) -> Option<u32> {
    match patch {
        None => current,
        Some(0) => None,
        Some(value) => Some(value),
    }
}

impl TagPatch {
    /// The values a file will have once this patch is written over `current`.
    pub fn apply_to(&self, current: &TagValues) -> TagValues {
        TagValues {
            title: text(&self.title, &current.title),
            artist: text(&self.artist, &current.artist),
            album: text(&self.album, &current.album),
            album_artist: text(&self.album_artist, &current.album_artist),
            track_no: number(self.track_no, current.track_no),
            disc_no: number(self.disc_no, current.disc_no),
            year: number(self.year, current.year),
            genre: text(&self.genre, &current.genre),
        }
    }
}

/// What the editor shows about one audio file.
pub struct FileTags {
    pub values: TagValues,
    pub duration_ms: u64,
    pub has_cover: bool,
}

pub fn read(path: &Path) -> Result<FileTags, String> {
    let tagged = lofty::read_from_path(path).map_err(|e| format!("unreadable tags: {e}"))?;
    let duration_ms = tagged.properties().duration().as_millis() as u64;
    let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) else {
        return Ok(FileTags {
            values: TagValues::default(),
            duration_ms,
            has_cover: false,
        });
    };
    Ok(FileTags {
        values: values_of(tag),
        duration_ms,
        has_cover: !tag.pictures().is_empty(),
    })
}

pub fn values_of(tag: &Tag) -> TagValues {
    TagValues {
        title: tag.title().map(|t| t.to_string()),
        artist: tag.artist().map(|t| t.to_string()),
        album: tag.album().map(|t| t.to_string()),
        album_artist: tag.get_string(&ItemKey::AlbumArtist).map(|t| t.to_string()),
        track_no: tag.track(),
        disc_no: tag.disk(),
        year: tag.year(),
        genre: tag.genre().map(|t| t.to_string()),
    }
}

/// Opens `path`, lets `change` alter its main tag (created if the file has none), and saves.
pub fn rewrite(path: &Path, change: impl FnOnce(&mut Tag)) -> Result<(), String> {
    let mut tagged = lofty::read_from_path(path).map_err(|e| format!("unreadable tags: {e}"))?;
    if tagged.primary_tag().is_none() {
        tagged.insert_tag(Tag::new(tagged.primary_tag_type()));
    }
    let tag = tagged
        .primary_tag_mut()
        .ok_or_else(|| "the file cannot carry tags".to_string())?;
    change(tag);
    tagged
        .save_to_path(path, WriteOptions::default())
        .map_err(|e| format!("could not save tags: {e}"))
}

/// Writes all eight fields: a `None` removes the tag.
pub fn write(path: &Path, values: &TagValues) -> Result<(), String> {
    rewrite(path, |tag| {
        set_text(tag, ItemKey::TrackTitle, &values.title);
        set_text(tag, ItemKey::TrackArtist, &values.artist);
        set_text(tag, ItemKey::AlbumTitle, &values.album);
        set_text(tag, ItemKey::AlbumArtist, &values.album_artist);
        set_text(tag, ItemKey::Genre, &values.genre);
        match values.track_no {
            Some(n) => tag.set_track(n),
            None => tag.remove_track(),
        }
        match values.disc_no {
            Some(n) => tag.set_disk(n),
            None => tag.remove_disk(),
        }
        match values.year {
            Some(n) => tag.set_year(n),
            None => tag.remove_year(),
        }
    })
}

fn set_text(tag: &mut Tag, key: ItemKey, value: &Option<String>) {
    match value {
        Some(text) => {
            tag.insert_text(key, text.clone());
        }
        None => tag.remove_key(&key),
    }
}
