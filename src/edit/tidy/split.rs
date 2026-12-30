//! One album that a music server shows as several, because its files name it, or whom it is by, in
//! more than one way.

use super::analyse::{blank, examples};
use super::finding::{Entry, FindingKind, Found, Spelling};
use super::keys;
use crate::edit::{FileEdit, TagPatch, TagValues};
use crate::norm::fold;
use std::collections::{BTreeMap, HashSet};

/// How many of an album's spellings are shown.
const SPELLINGS: usize = 6;

/// An album whose files are spelled differently, wherever they are. Files in one folder are the
/// folder's to report, unless others elsewhere spell it differently too.
pub fn across_folders(key: &str, entries: &[Entry]) -> Option<Found> {
    let folders: HashSet<&str> = entries.iter().map(|e| e.folder.as_str()).collect();
    if folders.len() < 2 || different_years(entries) {
        return None;
    }
    let tracks: Vec<&Entry> = entries.iter().collect();
    among(&format!("\u{2}{key}"), &tracks, false)
}

/// The split among the songs of one album, if there is one. `whole_folder` when they are all that
/// their folder holds.
pub fn among(about: &str, tracks: &[&Entry], whole_folder: bool) -> Option<Found> {
    let mut spellings = spellings(tracks);
    if spellings.len() < 2 {
        return None;
    }
    let target = target(tracks, whole_folder);
    let edits: Vec<FileEdit> = target
        .iter()
        .flat_map(|(by, album)| tracks.iter().filter_map(|t| renamed(t, by, album)))
        .collect();
    let commonest = spellings[0].clone();
    let home = tracks
        .iter()
        .find(|t| t.filed_under() == commonest.album_artist)?;
    let mut finding = blank(FindingKind::SplitAlbum, about, &home.folder);
    finding.album = Some(commonest.album);
    finding.album_artist = Some(commonest.album_artist);
    finding.files = match edits.len() {
        0 => tracks.len(),
        changed => changed,
    };
    finding.songs = tracks.len();
    finding.examples = examples(tracks.iter().copied());
    spellings.truncate(SPELLINGS);
    finding.spellings = spellings;
    finding.fix = target.map(|(by, album)| TagPatch {
        album_artist: Some(by),
        album: Some(album),
        ..Default::default()
    });
    Some(Found { finding, edits })
}

/// The edit that names `track` like the others, or `None` if it already is.
fn renamed(track: &Entry, by: &str, album: &str) -> Option<FileEdit> {
    let tags = &track.facts.tags;
    let differs = |current: &Option<String>, wanted: &str| {
        (current.as_deref() != Some(wanted)).then(|| wanted.to_string())
    };
    let patch = TagPatch {
        album_artist: differs(&tags.album_artist, by),
        album: differs(&tags.album, album),
        ..Default::default()
    };
    (patch.album_artist.is_some() || patch.album.is_some()).then(|| FileEdit {
        path: track.path.clone(),
        tags: patch,
        seen: Some(tags.clone()),
    })
}

fn spellings(tracks: &[&Entry]) -> Vec<Spelling> {
    let mut counts: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    for track in tracks {
        let album = track.facts.tags.album.as_deref().unwrap_or_default();
        *counts.entry((track.filed_under(), album)).or_default() += 1;
    }
    let mut all: Vec<Spelling> = counts
        .into_iter()
        .map(|((by, album), songs)| Spelling {
            album_artist: by.to_string(),
            album: album.to_string(),
            songs,
        })
        .collect();
    all.sort_by_key(|spelling| std::cmp::Reverse(spelling.songs));
    all
}

/// The album artist and the album name every file should have, when the files settle it.
fn target(tracks: &[&Entry], whole_folder: bool) -> Option<(String, String)> {
    let album = commonest(tracks.iter().filter_map(|t| t.facts.tags.album.as_deref()))?.0;
    let tagged = |tags: &TagValues| tags.album_artist.is_some();
    let explicit: Vec<&str> = tracks
        .iter()
        .filter(|t| tagged(&t.facts.tags))
        .map(|t| t.filed_under())
        .collect();
    let names: HashSet<String> = tracks
        .iter()
        .map(|t| keys::artist(t.filed_under()))
        .collect();
    if names.len() == 1 {
        // One artist, spelled in several ways. An album artist somebody typed says more than the
        // artist of a song, and a name without its guest more than one with.
        let every: Vec<&str> = tracks.iter().map(|t| t.filed_under()).collect();
        let alone: Vec<&str> = (every.iter().copied())
            .filter(|name| fold(name) == keys::artist(name))
            .collect();
        let from = [explicit, alone, every]
            .into_iter()
            .find(|names| !names.is_empty())?;
        let by = commonest(from.into_iter())?.0;
        return Some((by.to_string(), album.to_string()));
    }
    // Several artists. The files settle it only when they are clearly one record: the folder holds
    // nothing else, no two songs have the same number, and more than half name one album artist.
    let numbers: HashSet<_> = tracks
        .iter()
        .filter_map(|t| t.facts.tags.track_no.map(|n| (t.facts.tags.disc_no, n)))
        .collect();
    let (by, songs) = commonest(explicit.into_iter())?;
    let settled = whole_folder && numbers.len() == tracks.len() && songs * 2 > tracks.len();
    settled.then(|| (by.to_string(), album.to_string()))
}

/// The value given most often and how often, or `None` when two are as common.
fn commonest<'a>(values: impl Iterator<Item = &'a str>) -> Option<(&'a str, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let (best, most) = counts.iter().max_by_key(|(_, n)| **n)?;
    let ties = counts.values().filter(|n| *n == most).count();
    (ties == 1).then_some((*best, *most))
}

/// Two records of the same name by the same artist, years apart, are two records.
fn different_years(entries: &[Entry]) -> bool {
    let mut years: BTreeMap<(&str, Option<&str>), HashSet<u32>> = BTreeMap::new();
    for entry in entries {
        let spelling = (entry.filed_under(), entry.facts.tags.album.as_deref());
        years
            .entry(spelling)
            .or_default()
            .extend(entry.facts.tags.year);
    }
    let known: Vec<&HashSet<u32>> = years.values().filter(|years| !years.is_empty()).collect();
    known
        .iter()
        .enumerate()
        .any(|(at, one)| known[at + 1..].iter().any(|other| one.is_disjoint(other)))
}
