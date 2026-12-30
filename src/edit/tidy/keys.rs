//! What makes two files the same album, or the same recording, however they are spelled.

use super::finding::Entry;
use crate::norm::{fold, normalize_artist, recording_key};

const SEPARATOR: char = '\u{1}';

/// `folded`, or the plain text when folding leaves nothing. Albums called "+" and "÷" are two
/// albums, though neither has a letter in it.
fn or_plain(folded: String, text: &str) -> String {
    if folded.is_empty() {
        text.trim().to_lowercase()
    } else {
        folded
    }
}

/// An album's name with case, accents and punctuation set aside. Editions stay apart: only the
/// spelling is folded, so "Tidewater" and "Tidewater (Deluxe)" are two albums.
pub fn album(name: &str) -> String {
    or_plain(fold(name), name)
}

/// An artist's name the same way, with guests set aside.
pub fn artist(name: &str) -> String {
    or_plain(normalize_artist(name), name)
}

/// The three keys a file is looked up by, each absent when the tags it needs are.
#[derive(Default)]
pub struct Keys {
    /// The same for every spelling of one album.
    pub album: Option<String>,
    /// The album exactly as this file names it.
    pub spelling: Option<String>,
    pub song: Option<String>,
}

pub fn of(entry: &Entry) -> Keys {
    let tags = &entry.facts.tags;
    let filed_under = entry.filed_under();
    let song = tags
        .artist
        .as_deref()
        .zip(tags.title.as_deref())
        .map(|(by, title)| {
            let key = recording_key(by, title);
            let title = or_plain(key.title, title);
            [artist(by), title, key.variants].join(&SEPARATOR.to_string())
        });
    let Some(name) = tags.album.as_deref().filter(|_| !filed_under.is_empty()) else {
        return Keys {
            song,
            ..Default::default()
        };
    };
    Keys {
        album: Some(format!("{}{SEPARATOR}{}", artist(filed_under), album(name))),
        spelling: Some(format!("{filed_under}{SEPARATOR}{name}")),
        song,
    }
}
