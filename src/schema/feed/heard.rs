//! What each member of a circle played, counted while their plays are read.

use crate::schema::social::TASTE_DEPTH;
use crate::schema::StatEntry;
use crate::stats::Taste;
use std::collections::HashMap;

/// One member's plays in the recap's window: each track once, with how often and since when.
///
/// The recap's sections all ask about the same tracks. A list of plays would be walked, and every
/// name in it written out, once for each question.
pub(super) struct Heard {
    pub member: String,
    pub taste: Taste,
    /// By the "Title — Artist" the recap lists a track under.
    pub tracks: HashMap<String, Plays>,
    pub artists: HashMap<String, i64>,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Plays {
    pub count: i64,
    /// The earliest dated one, Unix seconds.
    pub first: Option<i64>,
}

impl Plays {
    fn and(self, more: Plays) -> Plays {
        Plays {
            count: self.count + more.count,
            first: match (self.first, more.first) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            },
        }
    }
}

/// Plays being counted: tracks by artist, both spelled as they were reported.
#[derive(Default)]
pub(super) struct Listening(HashMap<String, HashMap<String, Plays>>);

impl Listening {
    /// Counts a play, at `at` when its time can be read.
    pub fn add(&mut self, title: &str, artist: &str, at: Option<i64>) {
        let play = Plays {
            count: 1,
            first: at,
        };
        if let Some(plays) = self.0.get_mut(artist).and_then(|by| by.get_mut(title)) {
            *plays = plays.and(play);
            return;
        }
        let titles = self.0.entry(artist.to_string()).or_default();
        titles.insert(title.to_string(), play);
    }

    pub fn of(self, member: &str) -> Heard {
        let each = || {
            self.0.iter().flat_map(|(artist, titles)| {
                titles
                    .iter()
                    .map(move |(title, plays)| (title.as_str(), artist.as_str(), *plays))
            })
        };
        let mut tracks: HashMap<String, Plays> = HashMap::new();
        let mut artists: HashMap<String, i64> = HashMap::new();
        for (title, artist, plays) in each() {
            let (title, artist) = (title.trim(), artist.trim());
            let all = tracks.entry(format!("{title} — {artist}")).or_default();
            *all = all.and(plays);
            if !artist.is_empty() {
                crate::stats::bump(&mut artists, artist, plays.count);
            }
        }
        Heard {
            member: member.to_string(),
            taste: Taste::of(each().map(|(t, a, plays)| (t, a, plays.count)), TASTE_DEPTH),
            tracks,
            artists,
        }
    }
}

/// The circle's plays by name, most-played first.
pub(super) fn ranked<'a>(
    plays: impl Iterator<Item = (&'a String, i64)>,
    top_n: usize,
) -> Vec<(String, i64)> {
    let mut counts: HashMap<&str, i64> = HashMap::new();
    for (name, count) in plays {
        *counts.entry(name).or_default() += count;
    }
    crate::stats::rank(counts.into_iter().map(crate::stats::owned), top_n)
}

pub(super) fn to_entries(ranked: Vec<(String, i64)>, top_n: usize) -> Vec<StatEntry> {
    ranked
        .into_iter()
        .take(top_n)
        .map(|(name, value)| StatEntry { name, value })
        .collect()
}
