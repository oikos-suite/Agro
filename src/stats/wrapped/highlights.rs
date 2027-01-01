//! The details behind Replay's richer cards: the first song of the year, each top artist as a
//! trading card, the number one song's story, the year's shape by month, and how loyal it was.
//!
//! Kept beside [`super::compute_wrapped`] rather than inside it: those figures are the recap every
//! client has always read, these are the ones a newer client asks for on top. Same local-time rule
//! as the module above: every row is moved into the listener's offset before it is counted.

use super::longest_streak;
use crate::db::ScrobbleRow;
use crate::stats::listed_as;
use async_graphql::SimpleObject;
use chrono::{DateTime, Datelike, FixedOffset};
use std::collections::{HashMap, HashSet};

/// One play, for the card that opens the story on it.
#[derive(SimpleObject, Debug, Clone, PartialEq)]
pub struct ReplayPlay {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    /// RFC3339, in the offset the device reported it in.
    pub played_at: String,
}

/// One of the top artists, as much as a trading card shows.
#[derive(SimpleObject, Debug, Clone, PartialEq)]
pub struct ArtistHighlight {
    pub name: String,
    pub plays: i64,
    pub minutes: i64,
    /// The artist's first play of the period, RFC3339.
    pub first_play: String,
    /// The artist's most-played track in the period.
    pub top_track: String,
    /// The month (1–12) with the most plays of this artist.
    pub peak_month: i32,
}

/// One of the top tracks, for the number one's story and the receipt.
#[derive(SimpleObject, Debug, Clone, PartialEq)]
pub struct TrackHighlight {
    pub title: String,
    pub artist: String,
    pub plays: i64,
    pub minutes: i64,
    /// The very first play of this track in the whole history, not only this period: when it was
    /// discovered. RFC3339.
    pub discovered: String,
    /// The longest run of consecutive days this track was played on, within the period.
    pub longest_streak_days: i64,
}

#[derive(Debug, Default, Clone)]
pub struct ReplayHighlights {
    pub first_track: Option<ReplayPlay>,
    pub artists: Vec<ArtistHighlight>,
    pub tracks: Vec<TrackHighlight>,
    pub total_tracks: i64,
    pub total_albums: i64,
    /// The most-played artist of each month, January first; `None` for a month with no plays.
    pub top_artist_by_month: Vec<Option<String>>,
    /// Of the days with any play, the percentage on which the year's number one artist was also
    /// that day's most played. `None` when nothing was played.
    pub top_artist_day_share: Option<i32>,
}

#[derive(Default)]
struct Tally<'a> {
    plays: i64,
    secs: i64,
    first: Option<(i64, &'a str)>,
    by_month: [i64; 12],
    tracks: HashMap<&'a str, i64>,
    days: HashSet<(i32, u32)>,
}

impl<'a> Tally<'a> {
    fn add(&mut self, row: &'a ScrobbleRow, instant: i64, local: &DateTime<FixedOffset>) {
        self.plays += 1;
        self.secs += row.duration_secs.max(0);
        if self.first.as_ref().is_none_or(|(at, _)| instant < *at) {
            self.first = Some((instant, &row.played_at));
        }
        self.by_month[local.month0() as usize] += 1;
        *self.tracks.entry(&row.track_title).or_default() += 1;
        self.days.insert((local.year(), local.ordinal()));
    }
}

/// Computes the highlights for the same period [`super::compute_wrapped`] does, for its top
/// artists (up to [`TRADING_CARDS`]) and top tracks, given by name as it ranked them.
///
/// `rows` need only hold the period; `first_plays` has when each top track was first heard at all.
/// See `Db::first_plays`.
pub fn compute_highlights(
    rows: &[ScrobbleRow],
    first_plays: &HashMap<String, String>,
    year: i32,
    month: Option<i32>,
    zone: FixedOffset,
    top_artists: &[(String, i64)],
    top_tracks: &[(String, i64)],
) -> ReplayHighlights {
    let mut first: Option<(i64, &ScrobbleRow)> = None;
    let mut artists: HashMap<&str, Tally> = HashMap::new();
    let mut tracks: HashMap<String, Tally> = HashMap::new();
    let mut name = String::new();
    let mut albums = HashSet::new();
    let mut month_artists: [HashMap<&str, i64>; 12] = Default::default();
    let mut day_artists: HashMap<(i32, u32), HashMap<&str, i64>> = HashMap::new();

    for row in rows {
        let Ok(parsed) = DateTime::parse_from_rfc3339(&row.played_at) else {
            continue;
        };
        let instant = parsed.timestamp();
        let local = parsed.with_timezone(&zone);
        let in_period = local.year() == year && month.is_none_or(|m| local.month() as i32 == m);
        if !in_period {
            continue;
        }
        if first.is_none_or(|(at, _)| instant < at) {
            first = Some((instant, row));
        }
        artists
            .entry(row.artist_name.as_str())
            .or_default()
            .add(row, instant, &local);
        listed_as(&mut name, &row.track_title, &row.artist_name);
        match tracks.get_mut(&name) {
            Some(tally) => tally.add(row, instant, &local),
            None => tracks
                .entry(name.clone())
                .or_default()
                .add(row, instant, &local),
        }
        if let Some(album) = row.album_name.as_deref().filter(|a| !a.trim().is_empty()) {
            albums.insert((album, row.artist_name.as_str()));
        }
        *month_artists[local.month0() as usize]
            .entry(row.artist_name.as_str())
            .or_default() += 1;
        *day_artists
            .entry((local.year(), local.ordinal()))
            .or_default()
            .entry(row.artist_name.as_str())
            .or_default() += 1;
    }

    ReplayHighlights {
        first_track: first.map(|(_, row)| ReplayPlay {
            title: row.track_title.clone(),
            artist: row.artist_name.clone(),
            album: row.album_name.clone(),
            played_at: row.played_at.clone(),
        }),
        artists: top_artists
            .iter()
            .take(TRADING_CARDS)
            .filter_map(|(name, _)| artist_card(name, artists.get(name.as_str())?))
            .collect(),
        tracks: top_tracks
            .iter()
            .filter_map(|(key, _)| track_story(key, tracks.get(key)?, first_plays.get(key)?))
            .collect(),
        total_tracks: tracks.len() as i64,
        total_albums: albums.len() as i64,
        top_artist_by_month: month_artists.iter().map(leader).collect(),
        top_artist_day_share: day_share(top_artists.first().map(|(n, _)| n.as_str()), &day_artists),
    }
}

/// How many top artists get a card: Wrapped's pack of five.
pub const TRADING_CARDS: usize = 5;

fn artist_card(name: &str, tally: &Tally) -> Option<ArtistHighlight> {
    let top_track = leader(&tally.tracks)?;
    Some(ArtistHighlight {
        name: name.to_string(),
        plays: tally.plays,
        minutes: tally.secs / 60,
        first_play: tally.first?.1.to_string(),
        top_track,
        peak_month: peak_month(&tally.by_month)?,
    })
}

fn track_story(key: &str, tally: &Tally, discovered: &str) -> Option<TrackHighlight> {
    // Split on the last separator, as clients do: a title may contain one, an artist rarely does.
    let (title, artist) = key.rsplit_once(" — ")?;
    Some(TrackHighlight {
        title: title.to_string(),
        artist: artist.to_string(),
        plays: tally.plays,
        minutes: tally.secs / 60,
        discovered: discovered.to_string(),
        longest_streak_days: longest_streak(&tally.days),
    })
}

/// The name with the most plays, the name itself breaking ties so the answer does not depend on
/// hash order.
fn leader<K: AsRef<str>>(counts: &HashMap<K, i64>) -> Option<String> {
    counts
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.as_ref().cmp(a.0.as_ref())))
        .map(|(name, _)| name.as_ref().to_string())
}

fn peak_month(by_month: &[i64; 12]) -> Option<i32> {
    by_month
        .iter()
        .enumerate()
        .filter(|(_, &plays)| plays > 0)
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(index, _)| index as i32 + 1)
}

fn day_share(top: Option<&str>, days: &HashMap<(i32, u32), HashMap<&str, i64>>) -> Option<i32> {
    let top = top?;
    if days.is_empty() {
        return None;
    }
    let led = days
        .values()
        .filter(|artists| {
            let best = artists.values().copied().max().unwrap_or(0);
            artists.get(top).is_some_and(|&plays| plays == best)
        })
        .count();
    Some((led * 100 / days.len()) as i32)
}

#[cfg(test)]
mod tests;
