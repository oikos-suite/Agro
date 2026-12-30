//! Tags missing from some of an album's songs, filled with what the album itself says.

use super::album::Album;
use super::finding::{Entry, Example, FindingKind, Found};
use super::numbers;
use crate::edit::{FileEdit, TagPatch, TagValues};

impl Album<'_> {
    /// Songs without a value the others may agree on. It is suggested when every song that has one
    /// has the same, and at least half of them have one.
    pub fn missing<T: Clone + PartialEq>(
        &self,
        kind: FindingKind,
        value: impl Fn(&TagValues) -> Option<T>,
        patch: impl Fn(T) -> TagPatch,
    ) -> Option<Found> {
        let (with, without): (Vec<&Entry>, Vec<&Entry>) =
            (self.tracks.iter().copied()).partition(|t| value(&t.facts.tags).is_some());
        if without.is_empty() {
            return None;
        }
        let mut found = self.report(kind, &without);
        let shared = with
            .first()
            .and_then(|t| value(&t.facts.tags))
            .filter(|first| {
                with.len() >= without.len()
                    && with
                        .iter()
                        .all(|t| value(&t.facts.tags).as_ref() == Some(first))
            });
        if let Some(shared) = shared.filter(|_| !self.key.is_empty()) {
            found.suggest(&without, patch(shared));
        }
        Some(found)
    }

    /// The songs of an album that is not split are all filed under one name already, by their album
    /// artist or without one by their artist. Writing it where it is missing changes nothing else.
    pub fn album_artist(&self) -> Option<Found> {
        let without: Vec<&Entry> = (self.tracks.iter().copied())
            .filter(|t| t.facts.tags.album_artist.is_none())
            .collect();
        let by = without.first()?.filed_under().to_string();
        let mut found = self.report(FindingKind::MissingAlbumArtist, &without);
        if !by.is_empty() {
            let patch = TagPatch {
                album_artist: Some(by),
                ..Default::default()
            };
            found.suggest(&without, patch);
        }
        Some(found)
    }

    pub fn track_numbers(&self) -> Option<Found> {
        let without: Vec<&Entry> = (self.tracks.iter().copied())
            .filter(|t| t.facts.tags.track_no.is_none())
            .collect();
        if without.is_empty() {
            return None;
        }
        let mut found = self.report(FindingKind::MissingTrackNumber, &without);
        if let Some(numbered) = numbers::from_names(&self.tracks) {
            found.edits = numbered
                .iter()
                .map(|(track, tags)| FileEdit {
                    path: track.path.clone(),
                    tags: tags.clone(),
                    seen: Some(track.facts.tags.clone()),
                })
                .collect();
            // Each song gets its own number: the card shows them beside the names.
            found.finding.fix = Some(TagPatch::default());
            found.finding.examples = (found.edits.iter())
                .take(found.finding.examples.len())
                .map(|edit| Example {
                    path: edit.path.clone(),
                    track_no: edit.tags.track_no,
                })
                .collect();
        }
        Some(found)
    }
}

impl Found {
    /// Suggests writing the same thing to each of `tracks`.
    fn suggest(&mut self, tracks: &[&Entry], patch: TagPatch) {
        self.edits = tracks
            .iter()
            .map(|track| FileEdit {
                path: track.path.clone(),
                tags: patch.clone(),
                seen: Some(track.facts.tags.clone()),
            })
            .collect();
        self.finding.fix = Some(patch);
    }
}
