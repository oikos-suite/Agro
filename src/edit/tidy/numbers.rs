//! Track numbers read from file names, where the names of a whole album clearly carry them.

use super::finding::Entry;
use crate::edit::TagPatch;
use crate::norm::fold;
use regex::Regex;
use std::collections::HashSet;
use std::sync::LazyLock;

/// `01 - Song`, `1. Song`, `03_Song`, and `2-03 Song` with its disc. Two digits at most, so a name
/// that opens with a year is not a number.
static NUMBERED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:(\d)-)?(\d{1,2})(?:\s*[-._)]\s*|\s+)\S").expect("a literal pattern")
});

/// The number each song without one would get, or `None` when the names do not settle it.
///
/// Every song of the album must open with a number, no two with the same, and the songs that are
/// already numbered must agree with their names. "99 Luftballons" on its own proves nothing.
pub fn from_names<'a>(tracks: &[&'a Entry]) -> Option<Vec<(&'a Entry, TagPatch)>> {
    if tracks.len() < 2 {
        return None;
    }
    let mut places = HashSet::new();
    let mut numbered = Vec::new();
    for track in tracks {
        let tags = &track.facts.tags;
        let stem = track
            .name()
            .rsplit_once('.')
            .map_or(track.name(), |(stem, _)| stem);
        let found = NUMBERED.captures(stem)?;
        let number = |group: usize| -> Option<u32> { found.get(group)?.as_str().parse().ok() };
        let (disc, no) = (number(1), number(2).filter(|n| *n > 0)?);
        // The number is part of the song's own name.
        let is_the_title = tags
            .title
            .as_deref()
            .is_some_and(|title| fold(title) == fold(stem));
        if is_the_title || tags.track_no.is_some_and(|tagged| tagged != no) {
            return None;
        }
        if !places.insert((tags.disc_no.or(disc), no)) {
            return None;
        }
        if tags.track_no.is_none() {
            let patch = TagPatch {
                track_no: Some(no),
                disc_no: disc.filter(|_| tags.disc_no.is_none()),
                ..Default::default()
            };
            numbered.push((*track, patch));
        }
    }
    Some(numbered)
}
