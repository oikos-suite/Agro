//! The same recording held by more than one file. Nothing is suggested: which copy to keep is for
//! whoever listens to them.

use super::analyse::{blank, examples};
use super::finding::{Entry, FindingKind, Found, SongCopy};
use super::keys;
use crate::norm::DURATION_TOLERANCE_MS;

/// How many copies are shown side by side.
const COPIES: usize = 8;

/// The groups of copies among the files of one artist and title.
pub fn problems(key: &str, entries: Vec<Entry>) -> Vec<Found> {
    let mut groups: Vec<Vec<Entry>> = Vec::new();
    for entry in entries {
        match groups
            .iter_mut()
            .find(|group| group.iter().any(|other| same(other, &entry)))
        {
            Some(group) => group.push(entry),
            None => groups.push(vec![entry]),
        }
    }
    groups
        .iter()
        .filter(|group| group.len() > 1)
        .map(|group| found(key, group))
        .collect()
}

/// Whether two files of one artist and title are copies of each other.
///
/// They last as long, and nothing says they belong in two places: a song on its album and again on
/// a compilation is not a duplicate, nor are two songs of one folder with different numbers.
fn same(a: &Entry, b: &Entry) -> bool {
    let (one, other) = (&a.facts, &b.facts);
    if one.duration_ms.abs_diff(other.duration_ms) > DURATION_TOLERANCE_MS as u64 {
        return false;
    }
    if let (Some(x), Some(y)) = (&one.tags.album, &other.tags.album) {
        if keys::album(x) != keys::album(y) {
            return false;
        }
    }
    let place = |entry: &Entry| {
        let tags = &entry.facts.tags;
        tags.track_no.map(|track| (tags.disc_no, track))
    };
    match (place(a), place(b)) {
        (Some(x), Some(y)) if a.folder == b.folder => x == y,
        _ => true,
    }
}

fn found(key: &str, group: &[Entry]) -> Found {
    let first = &group[0];
    let filed = group.iter().find(|e| e.facts.tags.album.is_some());
    let home = filed.unwrap_or(first);
    // Several groups can share a key, so the group is told apart by its first file.
    let about = format!("{key}\u{1}{}", first.path);
    let mut finding = blank(FindingKind::Duplicate, &about, &home.folder);
    finding.title = first.facts.tags.title.clone();
    finding.album = home.facts.tags.album.clone();
    finding.album_artist = home.facts.tags.artist.clone();
    finding.files = group.len();
    finding.songs = group.len();
    finding.examples = examples(group);
    finding.copies = group
        .iter()
        .take(COPIES)
        .map(|entry| SongCopy {
            path: entry.path.clone(),
            album: entry.facts.tags.album.clone(),
            bitrate: entry.facts.bitrate,
            size: entry.size,
            duration_ms: entry.facts.duration_ms,
        })
        .collect();
    Found {
        finding,
        edits: Vec::new(),
    }
}
