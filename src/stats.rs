//! Listening statistics, aggregated across every device on an account.
//!
//! Deliberately a port of `history::stats` in the desktop client rather than a fresh design: that
//! computation is what its Home tab has always shown, and a centralised figure that disagreed with
//! the local one it replaces would read as data loss rather than as a wider view. Same buckets,
//! same tiebreaks, same definition of "today".
//!
//! The one thing that is genuinely different is the input. Locally it is one machine's JSONL file;
//! here it is every device's reported plays, which is the whole point.

use std::collections::HashMap;
use std::fmt::Write;

const DAY: i64 = 86_400;

/// Days in the daily bars. Matches the client's sparkline so the two can be compared.
const SPARKLINE_DAYS: usize = 14;

/// Days in the heatmap: eight weeks.
const HEATMAP_DAYS: usize = 56;

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub secs_today: i64,
    pub secs_week: i64,
    pub secs_total: i64,
    pub plays_total: i64,
    /// Consecutive 24-hour buckets ending now that contain at least one play.
    pub streak: i64,
    pub top_artists: Vec<(String, i64)>,
    pub top_albums: Vec<(String, i64)>,
    pub top_tracks: Vec<(String, i64)>,
    pub top_genres: Vec<(String, i64)>,
    /// Seconds per day, oldest first, ending with today.
    pub by_day: Vec<i64>,
    /// Seconds per day over the heatmap window, oldest first.
    pub heatmap: Vec<i64>,
    /// Seconds per hour of the day, index 0 = 00:00 UTC.
    pub by_hour: Vec<i64>,
    /// Seconds per device, most-listened first. Only meaningful across a fleet, so it has no
    /// counterpart in the single-machine version this is ported from.
    pub by_device: Vec<(String, i64)>,
    /// When the earliest play counted here happened, Unix seconds. None with no dated play. What
    /// lets a client turn an all-time total into a per-day average: ALL has no length of its own.
    pub first_played_at: Option<i64>,
}

/// The statistics of plays held in a list.
#[cfg(test)]
pub(crate) fn compute(rows: &[crate::db::ScrobbleRow], top_n: usize, now: i64) -> Stats {
    let mut tally = Tally::new(now);
    rows.iter().for_each(|row| tally.add(row.as_play()));
    tally.finish(top_n)
}

/// Writes "Title — Artist" over whatever `name` held.
pub(crate) fn listed_as(name: &mut String, title: &str, artist: &str) {
    name.clear();
    // Writing to a `String` cannot fail.
    let _ = write!(name, "{title} — {artist}");
}

pub(crate) fn bump(counts: &mut HashMap<String, i64>, name: &str, by: i64) {
    match counts.get_mut(name) {
        Some(count) => *count += by,
        None => {
            counts.insert(name.to_string(), by);
        }
    }
}

pub(crate) fn owned((name, count): (&str, i64)) -> (String, i64) {
    (name.to_string(), count)
}

pub(crate) fn rank(
    entries: impl Iterator<Item = (String, i64)>,
    top_n: usize,
) -> Vec<(String, i64)> {
    let mut entries: Vec<(String, i64)> = entries.collect();
    // Name as a tiebreak so the list does not jitter between equal counts.
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    entries.truncate(top_n);
    entries
}

pub(crate) fn parse_time(value: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.timestamp())
}

/// The earliest timestamp a period includes, as RFC3339, for the SQL to filter on.
///
/// `None` means everything, which is why the query takes an `Option` rather than a very old date:
/// a sentinel would quietly exclude anything stamped before it.
pub fn period_start(period: &str, now: i64) -> Option<String> {
    let days = match period.to_ascii_uppercase().as_str() {
        "DAY" => 1,
        "WEEK" => 7,
        "MONTH" => 30,
        "YEAR" => 365,
        _ => return None,
    };
    chrono::DateTime::from_timestamp(now - days * DAY, 0).map(|dt| dt.to_rfc3339())
}

/// The date `days` away from an instant's, as the text a play time starts with. `None`, which is no
/// bound at all, for a year that RFC3339 cannot write.
///
/// Play times are compared as text but written in the device's own offset, up to a day from UTC. A
/// bound two days out therefore keeps every play that could belong, whatever clock it was read on.
pub fn day_text(at: i64, days: i64) -> Option<String> {
    let date = chrono::DateTime::from_timestamp(at.checked_add(days * DAY)?, 0)?;
    (0..=9999)
        .contains(&chrono::Datelike::year(&date))
        .then(|| date.format("%Y-%m-%d").to_string())
}

mod tally;
mod taste;
#[cfg(test)]
mod tests;
pub(crate) mod wrapped;

pub use tally::Tally;
pub use taste::Taste;
