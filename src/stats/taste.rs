//! What two listeners are compared by.

use super::{owned, rank};
use std::collections::HashMap;

/// What an account plays most, which is all that two tastes are compared by.
#[derive(Debug, Default, Clone)]
pub struct Taste {
    pub top_artists: Vec<(String, i64)>,
    pub top_tracks: Vec<(String, i64)>,
}

impl Taste {
    /// From how often each track was played, as (title, artist, plays). The same lists, in the same
    /// order, that [`Tally`] ends with.
    pub fn of<'a>(tracks: impl Iterator<Item = (&'a str, &'a str, i64)>, top_n: usize) -> Self {
        let mut by_artist: HashMap<&str, i64> = HashMap::new();
        let mut by_name: HashMap<String, i64> = HashMap::new();
        for (title, artist, plays) in tracks {
            *by_artist.entry(artist).or_default() += plays;
            *by_name.entry(format!("{title} — {artist}")).or_default() += plays;
        }
        Taste {
            top_artists: rank(by_artist.into_iter().map(owned), top_n),
            top_tracks: rank(by_name.into_iter(), top_n),
        }
    }
}
