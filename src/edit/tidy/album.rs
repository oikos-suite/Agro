//! The albums of one folder: split in two, without a cover, or with tags missing.

use super::analyse::{blank, examples};
use super::finding::{Entry, EntryKind, FindingKind, Found, SMALL_COVER};
use super::keys;
use super::split;
use crate::edit::TagPatch;
use regex::Regex;
use std::collections::{BTreeMap, HashSet};
use std::sync::LazyLock;

/// `CD1`, `Disc 2`: a folder that is part of the album in the folder above.
static DISC_FOLDER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(cd|dis[ck])[ ._-]*\d+$").expect("a literal pattern"));

/// Songs of one album in one folder, or the folder's songs that name no album.
pub struct Album<'a> {
    pub folder: &'a str,
    /// Tells it from the folder's other albums. Empty for songs without one.
    pub key: String,
    pub tracks: Vec<&'a Entry>,
    images: Vec<&'a Entry>,
    /// Whether these songs are all the folder holds.
    whole_folder: bool,
    /// Whether the folder above has the cover.
    covered: bool,
}

/// Whether the folder is one disc of an album whose cover may be in the folder above.
pub fn is_disc(folder: &str) -> bool {
    DISC_FOLDER.is_match(folder.rsplit('/').next().unwrap_or_default())
}

/// `joined` are the albums already reported as split over several folders, and `covered` says the
/// folder above has the cover.
pub fn problems(
    folder: &str,
    entries: &[Entry],
    joined: &HashSet<String>,
    covered: bool,
) -> Vec<Found> {
    let images: Vec<&Entry> = entries
        .iter()
        .filter(|e| e.kind == EntryKind::Image)
        .collect();
    let mut found = Vec::new();
    for (key, tracks) in albums(entries) {
        let album = Album {
            folder,
            whole_folder: tracks.len() == entries.len() - images.len(),
            key,
            tracks,
            images: images.clone(),
            covered,
        };
        let elsewhere = album
            .tracks
            .iter()
            .any(|t| keys::of(t).album.is_some_and(|key| joined.contains(&key)));
        found.extend(album.problems(elsewhere));
    }
    found
}

/// The folder's songs by album. A folder with one album name is one album, whoever its songs are
/// by; in a folder that mixes several, two artists' "Greatest Hits" stay two.
fn albums(entries: &[Entry]) -> BTreeMap<String, Vec<&Entry>> {
    let readable = |e: &&Entry| e.kind == EntryKind::Track && e.error.is_none();
    let name_of = |e: &Entry| e.facts.tags.album.as_deref().map(keys::album);
    let names: HashSet<Option<String>> = entries.iter().filter(readable).map(name_of).collect();
    let mut albums: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for entry in entries.iter().filter(readable) {
        let key = match name_of(entry) {
            Some(name) if names.len() == 1 => name,
            Some(name) => keys::of(entry).album.unwrap_or(name),
            None => String::new(),
        };
        albums.entry(key).or_default().push(entry);
    }
    albums
}

impl Album<'_> {
    fn problems(&self, elsewhere: bool) -> Vec<Found> {
        let mut found = Vec::new();
        found.extend(self.cover());
        if !self.key.is_empty() {
            let split = split::among(&self.about(), &self.tracks, self.whole_folder);
            // Joining a split album gives every song its album artist.
            if split.is_none() && !elsewhere {
                found.extend(self.album_artist());
            }
            found.extend(split.filter(|_| !elsewhere));
            found.extend(self.track_numbers());
        }
        found.extend(self.missing(
            FindingKind::MissingYear,
            |tags| tags.year,
            |year| TagPatch {
                year: Some(year),
                ..Default::default()
            },
        ));
        found.extend(self.missing(
            FindingKind::MissingGenre,
            |tags| tags.genre.clone(),
            |genre| TagPatch {
                genre: Some(genre),
                ..Default::default()
            },
        ));
        found
    }

    fn about(&self) -> String {
        format!("{}\u{1}{}", self.folder, self.key)
    }

    /// A problem with some of the album's songs, without a fix yet.
    pub fn report(&self, kind: FindingKind, affected: &[&Entry]) -> Found {
        let mut finding = blank(kind, &self.about(), self.folder);
        let named = affected
            .iter()
            .find(|e| !self.key.is_empty() && !e.filed_under().is_empty());
        finding.album = affected.first().and_then(|e| e.facts.tags.album.clone());
        finding.album_artist = named.map(|e| e.filed_under().to_string());
        finding.files = affected.len();
        finding.songs = self.tracks.len();
        finding.examples = examples(affected.iter().copied());
        Found {
            finding,
            edits: Vec::new(),
        }
    }

    /// Servers show the image beside the songs first, and one inside them without it. Songs that
    /// are no album each show their own.
    fn cover(&self) -> Option<Found> {
        if !self.images.is_empty() {
            let known: Option<Vec<u32>> = self.images.iter().map(|e| e.facts.cover_px).collect();
            return self.small(known?.into_iter().max()?, &self.tracks);
        }
        let bare: Vec<&Entry> = (self.tracks.iter().copied())
            .filter(|t| !t.facts.has_cover)
            .collect();
        let single = self.key.is_empty();
        if single && !bare.is_empty() || bare.len() == self.tracks.len() {
            return (!self.covered).then(|| self.report(FindingKind::MissingCover, &bare));
        }
        let small: Vec<&Entry> = (self.tracks.iter().copied())
            .filter(|t| t.facts.cover_px.is_some_and(|px| px < SMALL_COVER))
            .collect();
        let largest = self.tracks.iter().filter_map(|t| t.facts.cover_px).max()?;
        match single {
            true => self.small(small.iter().filter_map(|t| t.facts.cover_px).max()?, &small),
            false => self.small(largest, &self.tracks),
        }
    }

    fn small(&self, px: u32, affected: &[&Entry]) -> Option<Found> {
        (px < SMALL_COVER).then(|| {
            let mut found = self.report(FindingKind::SmallCover, affected);
            found.finding.cover_px = Some(px);
            found
        })
    }
}
