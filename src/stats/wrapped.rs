//! The year (or month) in review — "Agro Replay".
//!
//! Split out of [`crate::stats`] rather than left beside it: the two answer different questions.
//! [`crate::stats::Tally`] reports a rolling window ending *now*, which is what a dashboard wants;
//! this one reports a **calendar** period, which is what a recap wants. A recap of "the last 365
//! days" is not a recap of 2026, and the difference shows up every January.
//!
//! ## Everything here is local time
//!
//! Plays are stored as RFC3339 in whatever offset the reporting device used, and the hour buckets,
//! the day buckets and — critically — *which year a play belongs to* all have to be answered in the
//! listener's own time. A play at 23:30 on 31 December lands in the wrong recap otherwise. So every
//! row is shifted into a caller-supplied fixed offset before anything is counted.
//!
//! A fixed offset rather than an IANA zone is a deliberate limit: a recap spanning a daylight-saving
//! change attributes up to an hour of plays to the neighbouring hour bucket. That moves the peak
//! only when two hours are already within that margin of each other, and the alternative is a new
//! dependency for one card.

use crate::db::ScrobbleRow;
use crate::stats::{bump, day_text, listed_as, owned, rank};
use chrono::{Datelike, FixedOffset, Timelike};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default, Clone)]
pub struct AgroWrapped {
    pub year: i32,
    pub month: Option<i32>,
    pub total_minutes: i64,
    pub total_plays: i64,
    pub top_artists: Vec<(String, i64)>,
    pub top_tracks: Vec<(String, i64)>,
    pub top_albums: Vec<(String, i64)>,
    pub top_genres: Vec<(String, i64)>,
    /// Kept for the clients that already read it, and still in UTC so it keeps meaning what it did.
    pub top_hour_utc: Option<i32>,
    /// The same peak, in the caller's offset. This is the one a recap should show.
    pub top_hour_local: Option<i32>,
    /// The longest run of consecutive days with a play. See [`longest_streak`].
    pub longest_streak_days: i64,
    /// Days with any play at all — a different figure, and a card of its own.
    pub active_days_count: i64,
    pub new_artists_count: i64,
    /// Distinct artists in the period. [`AgroWrapped::top_artists`] is a top-N, so its length says
    /// nothing: a listener with eleven artists and one with four hundred both have ten.
    pub total_artists: i64,
    /// Plays per calendar month, January first. Always twelve entries, even for a month recap,
    /// so the client never has to check the length before indexing.
    pub by_month: Vec<i64>,
    /// Plays per hour of the local day, index 0 = midnight.
    pub by_hour: Vec<i64>,
    /// Plays per device, most-played first. Every device, not a top-N — a fleet is a handful of
    /// machines and the interesting one is often the least used.
    pub by_device: Vec<(String, i64)>,
    /// The first and last play of the period, as RFC3339, for the cards that open and close on one.
    pub first_play: Option<String>,
    pub last_play: Option<String>,
}

/// The furthest a clock is from UTC is fourteen hours ahead and twelve behind; ISO 8601 allows
/// eighteen either way. An offset beyond that is not a time zone at all, and in practice it is
/// the right offset in the wrong unit: seconds (3600 for UTC+1) or milliseconds.
pub const MAX_OFFSET_MINUTES: i32 = 18 * 60;

/// The listener's clock, from the `utcOffsetMinutes` a client sends: minutes east of UTC.
///
/// Refused rather than guessed at when out of range. Every Replay resolver reads it through here,
/// so they agree: `agroWrapped` used to treat a bad offset as UTC, and quietly bucketed the
/// recap's hours and days on the wrong clock, while the standing and circle cards refused the very
/// same number. The message names the unit, because that is almost always the mistake.
pub fn listener_zone(offset_minutes: i32) -> Result<FixedOffset, String> {
    let in_range = (-MAX_OFFSET_MINUTES..=MAX_OFFSET_MINUTES).contains(&offset_minutes);
    in_range
        .then(|| FixedOffset::east_opt(offset_minutes * 60))
        .flatten()
        .ok_or_else(|| {
            format!(
                "utcOffsetMinutes is minutes east of UTC, between -{MAX_OFFSET_MINUTES} and \
                 {MAX_OFFSET_MINUTES}; got {offset_minutes}. UTC+1 is 60 (3600 would be seconds)."
            )
        })
}

/// The text bounds that hold every play a recap could count, on any listener's clock. `None` for a
/// period that is not in the calendar, which holds no plays.
pub fn period_window(year: i32, month: Option<i32>) -> Option<(Option<String>, Option<String>)> {
    let first = u32::try_from(month.unwrap_or(1)).ok()?;
    let start = chrono::NaiveDate::from_ymd_opt(year, first, 1)?;
    let months = chrono::Months::new(if month.is_some() { 1 } else { 12 });
    let end = start.checked_add_months(months)?;
    let midnight = |date: chrono::NaiveDate| date.and_time(chrono::NaiveTime::MIN).and_utc();
    Some((
        day_text(midnight(start).timestamp(), -2),
        day_text(midnight(end).timestamp(), 2),
    ))
}

/// Computes an "Agro Replay" recap for a calendar year, or one month of it, on the listener's
/// clock (see [`listener_zone`], and the module comment for why not UTC).
///
/// `rows` need only hold the plays of [`period_window`]. `past` is what came before them: the
/// artists played then are not new. See `Db::plays_before`.
pub fn compute_wrapped(
    rows: &[ScrobbleRow],
    past: &HashMap<String, i64>,
    year: i32,
    month: Option<i32>,
    top_n: usize,
    zone: FixedOffset,
) -> AgroWrapped {
    let mut prior_artists: HashSet<&str> = past.keys().map(String::as_str).collect();
    let mut period_rows = Vec::new();

    for row in rows {
        if let Ok(parsed) = chrono::DateTime::parse_from_rfc3339(&row.played_at) {
            let local = parsed.with_timezone(&zone);
            let row_year = local.year();
            let row_month = local.month() as i32;

            let in_period = match month {
                Some(m) => row_year == year && row_month == m,
                None => row_year == year,
            };
            let before_period = match month {
                Some(m) => row_year < year || (row_year == year && row_month < m),
                None => row_year < year,
            };

            if before_period {
                prior_artists.insert(&row.artist_name);
            } else if in_period {
                period_rows.push((row, parsed, local));
            }
        }
    }

    let mut artists: HashMap<&str, i64> = HashMap::new();
    let mut albums: HashMap<String, i64> = HashMap::new();
    let mut tracks: HashMap<String, i64> = HashMap::new();
    let mut genres: HashMap<&str, i64> = HashMap::new();
    let mut devices: HashMap<&str, i64> = HashMap::new();
    let mut hour_counts = [0i64; 24];
    let mut hour_counts_utc = [0i64; 24];
    let mut month_counts = [0i64; 12];
    let mut active_days: HashSet<(i32, u32)> = HashSet::new();
    let mut total_secs = 0i64;
    let mut name = String::new();

    for (row, utc, local) in &period_rows {
        total_secs += row.duration_secs.max(0);

        *artists.entry(row.artist_name.as_str()).or_default() += 1;
        *devices.entry(row.device_name.as_str()).or_default() += 1;

        let album = row.album_name.as_deref().unwrap_or("Unknown Album");
        listed_as(&mut name, album, &row.artist_name);
        bump(&mut albums, &name, 1);
        listed_as(&mut name, &row.track_title, &row.artist_name);
        bump(&mut tracks, &name, 1);

        if let Some(genre) = row.genre.as_deref().filter(|g| !g.trim().is_empty()) {
            *genres.entry(genre).or_default() += 1;
        }

        hour_counts[local.hour() as usize] += 1;
        hour_counts_utc[utc.naive_utc().hour() as usize] += 1;
        month_counts[(local.month() - 1) as usize] += 1;
        active_days.insert((local.year(), local.ordinal()));
    }

    let peak = |counts: &[i64; 24]| {
        counts
            .iter()
            .enumerate()
            .max_by_key(|(_, &count)| count)
            .filter(|(_, &count)| count > 0)
            .map(|(hour, _)| hour as i32)
    };

    // Sorted by the instant, not by the local wall clock, so devices in different offsets still
    // order correctly against each other.
    let mut ordered: Vec<&str> = period_rows
        .iter()
        .map(|(row, _, _)| row.played_at.as_str())
        .collect();
    ordered.sort_by_key(|at| crate::stats::parse_time(at));

    let total_artists = artists.len() as i64;
    let new_artists_count = artists
        .keys()
        .filter(|a| !prior_artists.contains(*a))
        .count() as i64;

    AgroWrapped {
        year,
        month,
        total_minutes: total_secs / 60,
        total_plays: period_rows.len() as i64,
        top_artists: rank(artists.into_iter().map(owned), top_n),
        top_tracks: rank(tracks.into_iter(), top_n),
        top_albums: rank(albums.into_iter(), top_n),
        top_genres: rank(genres.into_iter().map(owned), top_n),
        top_hour_utc: peak(&hour_counts_utc),
        top_hour_local: peak(&hour_counts),
        longest_streak_days: longest_streak(&active_days),
        active_days_count: active_days.len() as i64,
        new_artists_count,
        total_artists,
        by_month: month_counts.to_vec(),
        by_hour: hour_counts.to_vec(),
        by_device: rank(devices.into_iter().map(owned), usize::MAX),
        first_play: ordered.first().map(|at| at.to_string()),
        last_play: ordered.last().map(|at| at.to_string()),
    }
}

/// The longest run of consecutive days, which is what a streak is.
///
/// This used to be `active_days.len()` — the number of days with *any* play. For someone who
/// listens most days that is near 365 and reads as a year-long streak nobody actually had.
///
/// The `(year, ordinal)` pairs are converted to absolute day numbers first. Comparing the pairs
/// directly would break every run at the turn of the year, since 1 January is ordinal 1 and the
/// 31 December before it is ordinal 365 or 366.
fn longest_streak(active_days: &HashSet<(i32, u32)>) -> i64 {
    let mut days: Vec<i64> = active_days
        .iter()
        .filter_map(|&(year, ordinal)| {
            chrono::NaiveDate::from_yo_opt(year, ordinal).map(|d| d.num_days_from_ce() as i64)
        })
        .collect();
    days.sort_unstable();
    days.dedup();

    let mut best = 0i64;
    let mut run = 0i64;
    let mut previous: Option<i64> = None;
    for day in days {
        run = if previous == Some(day - 1) {
            run + 1
        } else {
            1
        };
        best = best.max(run);
        previous = Some(day);
    }
    best
}

/// Half-open RFC3339 bounds of a calendar year in a fixed offset, `[start, end)`, or `None` for a
/// year outside what dates can represent.
///
/// Half-open so this year and the next partition the history rather than sharing midnight.
pub fn year_bounds(year: i32, zone: FixedOffset) -> Option<(String, String)> {
    let start = chrono::NaiveDate::from_ymd_opt(year, 1, 1)?
        .and_hms_opt(0, 0, 0)?
        .and_local_timezone(zone)
        .single()?;
    let end = chrono::NaiveDate::from_ymd_opt(year + 1, 1, 1)?
        .and_hms_opt(0, 0, 0)?
        .and_local_timezone(zone)
        .single()?;
    Some((start.to_rfc3339(), end.to_rfc3339()))
}

pub mod highlights;

#[cfg(test)]
mod tests;
