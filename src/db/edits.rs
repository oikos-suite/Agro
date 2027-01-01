//! The metadata editor's journal: every batch, every change in it, and whether it is in effect.
//!
//! Written before a file is touched and updated after each change, so a crash halfway through a
//! batch leaves a record of exactly which changes happened, and undo can reverse just those.

use crate::db::cached::CachedStatements;
use crate::db::Db;
use crate::edit::{Change, TagValues};
use crate::lock::LockExt;
use crate::norm::recording_key;
use rusqlite::{params, OptionalExtension, Result};

/// How many batches the history shows.
pub const HISTORY_LIMIT: i64 = 50;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BatchState {
    Applying,
    Applied,
    Failed,
    Undoing,
    Undone,
}

impl BatchState {
    pub fn as_str(self) -> &'static str {
        match self {
            BatchState::Applying => "applying",
            BatchState::Applied => "applied",
            BatchState::Failed => "failed",
            BatchState::Undoing => "undoing",
            BatchState::Undone => "undone",
        }
    }
}

pub struct BatchRow {
    pub id: String,
    pub account: String,
    pub server_user: String,
    pub label: Option<String>,
    pub created_at: i64,
    pub state: String,
    pub note: Option<String>,
}

impl Db {
    /// Journals a batch and its changes, none of them done yet.
    pub fn insert_edit_batch(&self, batch: &BatchRow, changes: &[Change]) -> Result<()> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        tx.execute_cached(
            "INSERT INTO edit_batches (id, account, server_user, label, created_at, state, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                batch.id,
                batch.account,
                batch.server_user,
                batch.label,
                batch.created_at,
                batch.state,
                batch.note
            ],
        )?;
        for (seq, change) in changes.iter().enumerate() {
            let json = serde_json::to_string(change)
                .map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            tx.execute_cached(
                "INSERT INTO edit_changes (batch_id, seq, change_json) VALUES (?1, ?2, ?3)",
                params![batch.id, seq as i64, json],
            )?;
        }
        tx.commit()
    }

    pub fn set_edit_change_done(&self, batch_id: &str, seq: usize, done: bool) -> Result<()> {
        self.conn.lock_recover().execute_cached(
            "UPDATE edit_changes SET done = ?3 WHERE batch_id = ?1 AND seq = ?2",
            params![batch_id, seq as i64, done],
        )?;
        Ok(())
    }

    pub fn set_edit_batch_state(
        &self,
        batch_id: &str,
        state: BatchState,
        note: Option<&str>,
    ) -> Result<()> {
        self.conn.lock_recover().execute_cached(
            "UPDATE edit_batches SET state = ?2, note = ?3 WHERE id = ?1",
            params![batch_id, state.as_str(), note],
        )?;
        Ok(())
    }

    /// Newest first.
    pub fn edit_batches(&self, limit: i64) -> Result<Vec<BatchRow>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT id, account, server_user, label, created_at, state, note
             FROM edit_batches ORDER BY created_at DESC, rowid DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(BatchRow {
                id: row.get(0)?,
                account: row.get(1)?,
                server_user: row.get(2)?,
                label: row.get(3)?,
                created_at: row.get(4)?,
                state: row.get(5)?,
                note: row.get(6)?,
            })
        })?;
        rows.collect()
    }

    /// The newest batch that has not been undone: the only one undo may touch, so batches are
    /// always unwound in the reverse of the order they were made.
    pub fn latest_live_edit_batch(&self) -> Result<Option<String>> {
        self.read()
            .query_row_cached(
                "SELECT id FROM edit_batches WHERE state != 'undone'
                 ORDER BY created_at DESC, rowid DESC LIMIT 1",
                [],
                |row| row.get(0),
            )
            .optional()
    }

    /// A batch's changes in order, each with whether it is in effect.
    pub fn edit_changes(&self, batch_id: &str) -> Result<Vec<(Change, bool)>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT change_json, done FROM edit_changes WHERE batch_id = ?1 ORDER BY seq",
        )?;
        let rows = stmt.query_map(params![batch_id], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
        })?;
        rows.map(|row| {
            let (json, done) = row?;
            let change = serde_json::from_str(&json).map_err(|e| {
                rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, e.into())
            })?;
            Ok((change, done))
        })
        .collect()
    }

    /// Where an album's archived files are, as `libraryAlbum` names the album: album artist (or
    /// artist), then album. Paths are relative to the library root.
    pub fn album_archived_paths(&self, album_artist: &str, album: &str) -> Result<Vec<String>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT archived_path FROM library_tracks
              WHERE archived_path IS NOT NULL
                AND COALESCE(album_artist, artist) = ?1 AND COALESCE(album, '') = ?2
              ORDER BY archived_path",
        )?;
        let rows = stmt.query_map(params![album_artist, album], |row| row.get(0))?;
        rows.collect()
    }

    /// Keeps the upload index pointing at a file the editor moved.
    pub fn move_archived_path(&self, from: &str, to: &str) -> Result<()> {
        self.conn.lock_recover().execute_cached(
            "UPDATE library_tracks SET archived_path = ?2, updated_at = ?3 WHERE archived_path = ?1",
            params![from, to, chrono::Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    /// Keeps the upload index's metadata in step with a file the editor retagged. Title and
    /// artist cannot be empty in the index, so a cleared one keeps its old value there.
    pub fn retag_archived(&self, path: &str, values: &TagValues) -> Result<()> {
        let conn = self.conn.lock_recover();
        let current: Option<(String, String)> = conn
            .query_row_cached(
                "SELECT artist, title FROM library_tracks WHERE archived_path = ?1",
                params![path],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        let Some((artist, title)) = current else {
            return Ok(());
        };
        let artist = values.artist.clone().unwrap_or(artist);
        let title = values.title.clone().unwrap_or(title);
        let key = recording_key(&artist, &title);
        conn.execute_cached(
            "UPDATE library_tracks SET title = ?2, artist = ?3, album = ?4, album_artist = ?5,
                 track_no = ?6, disc_no = ?7, year = ?8, genre = ?9, norm_artist = ?10,
                 norm_title = ?11, norm_variants = ?12, updated_at = ?13
             WHERE archived_path = ?1",
            params![
                path,
                title,
                artist,
                values.album,
                values.album_artist,
                values.track_no,
                values.disc_no,
                values.year,
                values.genre,
                key.artist,
                key.title,
                key.variants,
                chrono::Utc::now().to_rfc3339()
            ],
        )?;
        Ok(())
    }
}
