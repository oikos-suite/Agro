//! What a whole history has to say, asked without reading the whole history.
//!
//! Some answers need every play an account ever made: when the first one was, whether an artist is
//! new, whether this play is the hundredth. Loading them all to find out costs more with every play,
//! so the recent plays are loaded and the older ones are only counted, from an index.
//!
//! Play times are text, in whatever offset the device wrote them, and may not be times at all. A
//! bound compared as text therefore leaves room on both sides ([`crate::stats::day_text`]), and what
//! falls in it is decided by the instant, as everywhere else.

use super::Db;
use crate::db::feed::{events_for, FeedItem};
use crate::stats::{day_text, parse_time, Taste};
use rusqlite::{params, Result};
use std::collections::HashMap;

const DAY: i64 = 86_400;

impl Db {
    /// When the earliest play written from `since` on happened, Unix seconds.
    pub fn first_played_at(&self, user_id: &str, since: Option<&str>) -> Result<Option<i64>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT played_at FROM scrobbles
              WHERE user_id = ?1 AND played_at >= COALESCE(?2, '')
              ORDER BY played_at",
        )?;
        let first = earliest(stmt.query(params![user_id, since])?)?;
        Ok(first.map(|(at, _)| at))
    }

    /// The first play ever of each track in a top list, by the "Title — Artist" it is listed under.
    pub fn first_plays(
        &self,
        user_id: &str,
        tracks: &[(String, i64)],
    ) -> Result<HashMap<String, String>> {
        const SEPARATOR: &str = " — ";
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT played_at FROM scrobbles
              WHERE user_id = ?1 AND track_title = ?2 AND artist_name = ?3
              ORDER BY played_at",
        )?;
        let mut firsts = HashMap::new();
        for (name, _) in tracks {
            let mut first: Option<(i64, String)> = None;
            // A title or an artist may hold the separator as well, and then the name alone does not
            // say where one ends. Every reading of it is the same entry in the list.
            for (at, _) in name.match_indices(SEPARATOR) {
                let (title, artist) = (&name[..at], &name[at + SEPARATOR.len()..]);
                let found = earliest(stmt.query(params![user_id, title, artist])?)?;
                first = match (first, found) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (a, b) => a.or(b),
                };
            }
            if let Some((_, played_at)) = first {
                firsts.insert(name.clone(), played_at);
            }
        }
        Ok(firsts)
    }

    /// How many dated plays of each artist were written before `before`; none without a bound.
    pub fn plays_before(
        &self,
        user_id: &str,
        before: Option<&str>,
    ) -> Result<HashMap<String, i64>> {
        let mut counts = HashMap::new();
        let Some(before) = before else {
            return Ok(counts);
        };
        let conn = self.read();
        // Named, because the planner would rather walk the plays by time and open each for its artist.
        let mut stmt = conn.prepare_cached(
            "SELECT artist_name, played_at FROM scrobbles INDEXED BY idx_scrobbles_artist
              WHERE user_id = ?1 AND played_at < ?2
              ORDER BY artist_name",
        )?;
        let mut rows = stmt.query(params![user_id, before])?;
        let (mut artist, mut plays) = (String::new(), 0);
        while let Some(row) = rows.next()? {
            let name = row.get_ref(0)?.as_str()?;
            if name != artist {
                if plays > 0 {
                    counts.insert(std::mem::take(&mut artist), plays);
                }
                (artist, plays) = (name.to_string(), 0);
            }
            plays += i64::from(parse_time(row.get_ref(1)?.as_str()?).is_some());
        }
        if plays > 0 {
            counts.insert(artist, plays);
        }
        Ok(counts)
    }

    /// The artists and tracks an account has played most, `top_n` of each.
    pub fn taste_of(&self, user_id: &str, top_n: usize) -> Result<Taste> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT track_title, artist_name, COUNT(*) FROM scrobbles
              WHERE user_id = ?1 GROUP BY artist_name, track_title",
        )?;
        let rows = stmt.query_map(params![user_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        let tracks = rows.collect::<Result<Vec<(String, String, i64)>>>()?;
        let counts = tracks
            .iter()
            .map(|(t, a, plays)| (t.as_str(), a.as_str(), *plays));
        Ok(Taste::of(counts, top_n))
    }

    /// Every event an account's plays caused since `since`, newest first. See [`events_for`].
    pub fn activity_of(&self, user_id: &str, since: i64, now: i64) -> Result<Vec<FeedItem>> {
        // "On repeat" looks at the last day, whatever `since` is.
        let from = day_text(since.min(now - DAY), -2);
        let rows = self.scrobble_rows_between(user_id, from.as_deref(), None)?;
        let past = self.plays_before(user_id, from.as_deref())?;
        Ok(events_for(&rows, &past, since, now))
    }
}

/// The earliest instant among play times that arrive in the order of their text.
///
/// The first of them need not be it: 01:00 at UTC+2 is written after 00:00 UTC and came before it.
/// Two days on, no offset can make up the difference, and the rest are not read.
fn earliest(mut rows: rusqlite::Rows<'_>) -> Result<Option<(i64, String)>> {
    let mut first: Option<(i64, String)> = None;
    let mut enough: Option<String> = None;
    while let Some(row) = rows.next()? {
        let played_at = row.get_ref(0)?.as_str()?;
        if enough.as_deref().is_some_and(|enough| played_at >= enough) {
            break;
        }
        if let Some(at) = parse_time(played_at) {
            if first.as_ref().is_none_or(|(held, _)| at < *held) {
                first = Some((at, played_at.to_string()));
                enough = day_text(at, 2);
            }
        }
    }
    Ok(first)
}

#[cfg(test)]
mod tests;
