//! Reading plays back, as a list or one at a time.

use crate::db::Db;
use rusqlite::{params, Result};

impl Db {
    /// Raw plays for an account, newest last.
    ///
    /// Deliberately returns rows rather than aggregates. The desktop client already computes a
    /// specific set of statistics from a local history file, and the numbers here have to agree
    /// with those exactly or switching a device between local and centralised stats looks like data
    /// loss. Sharing the *shape* of the computation is how that is guaranteed, so the aggregation
    /// lives in one place (`stats.rs`) rather than being re-expressed in SQL.
    pub fn scrobble_rows(
        &self,
        user_id: &str,
        device_name: Option<&str>,
        since: Option<&str>,
    ) -> Result<Vec<ScrobbleRow>> {
        let mut out = Vec::new();
        self.each_play(user_id, device_name, (since, None), |play| {
            out.push(play.to_row());
        })?;
        Ok(out)
    }

    /// The plays written from `since` up to, but not including, `until`. Both are compared as text:
    /// see [`crate::stats::day_text`] for bounds that miss nothing.
    pub fn scrobble_rows_between(
        &self,
        user_id: &str,
        since: Option<&str>,
        until: Option<&str>,
    ) -> Result<Vec<ScrobbleRow>> {
        let mut out = Vec::new();
        self.each_play(user_id, None, (since, until), |play| {
            out.push(play.to_row());
        })?;
        Ok(out)
    }

    /// Hands every play to `visit`, oldest first, without keeping any.
    ///
    /// What a whole history is counted through: reading it into a list first costs more than the
    /// counting does.
    ///
    /// The account's devices are looked up once, in `mine`, and each play takes its device's name
    /// from there. A play is one row whatever is registered, even two devices of the same name.
    ///
    /// Any text sorts at or after `''` and before any blob, so an absent bound still leaves a range
    /// the `(user_id, played_at)` index can walk.
    pub fn each_play(
        &self,
        user_id: &str,
        device_name: Option<&str>,
        (since, until): (Option<&str>, Option<&str>),
        mut visit: impl FnMut(Play<'_>),
    ) -> Result<()> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "WITH mine AS MATERIALIZED (
                 SELECT device_id, petname FROM registered_nodes WHERE user_id = ?1 COLLATE NOCASE
             )
             SELECT s.track_title, s.artist_name, s.album_name, s.genre, s.duration_secs,
                    COALESCE((SELECT NULLIF(petname, '') FROM mine WHERE device_id = s.device_name),
                             s.device_name),
                    s.played_at
             FROM scrobbles s
             WHERE s.user_id = ?1
               AND (?2 IS NULL OR s.device_name = ?2 OR s.device_name IN (
                       SELECT device_id FROM mine WHERE ?2 IN (device_id, petname)
                       UNION SELECT petname FROM mine WHERE ?2 IN (device_id, petname)))
               AND s.played_at >= COALESCE(?3, '')
               AND s.played_at < COALESCE(?4, x'')
             ORDER BY s.played_at",
        )?;
        let mut rows = stmt.query(params![user_id, device_name, since, until])?;
        while let Some(row) = rows.next()? {
            visit(Play {
                track_title: row.get_ref(0)?.as_str()?,
                artist_name: row.get_ref(1)?.as_str()?,
                album_name: row.get_ref(2)?.as_str_or_null()?,
                genre: row.get_ref(3)?.as_str_or_null()?,
                duration_secs: row.get(4)?,
                device_name: row.get_ref(5)?.as_str()?,
                played_at: row.get_ref(6)?.as_str()?,
            });
        }
        Ok(())
    }
}

/// One play, as stored.
pub struct ScrobbleRow {
    pub track_title: String,
    pub artist_name: String,
    pub album_name: Option<String>,
    pub genre: Option<String>,
    pub duration_secs: i64,
    pub device_name: String,
    pub played_at: String,
}

/// One play, for as long as its row is being read.
#[derive(Clone, Copy)]
pub struct Play<'a> {
    pub track_title: &'a str,
    pub artist_name: &'a str,
    pub album_name: Option<&'a str>,
    pub genre: Option<&'a str>,
    pub duration_secs: i64,
    pub device_name: &'a str,
    pub played_at: &'a str,
}

impl Play<'_> {
    fn to_row(self) -> ScrobbleRow {
        ScrobbleRow {
            track_title: self.track_title.to_string(),
            artist_name: self.artist_name.to_string(),
            album_name: self.album_name.map(str::to_string),
            genre: self.genre.map(str::to_string),
            duration_secs: self.duration_secs,
            device_name: self.device_name.to_string(),
            played_at: self.played_at.to_string(),
        }
    }
}

impl ScrobbleRow {
    pub fn as_play(&self) -> Play<'_> {
        Play {
            track_title: &self.track_title,
            artist_name: &self.artist_name,
            album_name: self.album_name.as_deref(),
            genre: self.genre.as_deref(),
            duration_secs: self.duration_secs,
            device_name: &self.device_name,
            played_at: &self.played_at,
        }
    }
}
