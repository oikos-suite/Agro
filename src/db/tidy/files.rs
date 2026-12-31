//! The files as they were last read.

use crate::db::cached::CachedStatements;
use crate::db::Db;
use crate::edit::{Entry, EntryKind, Keys};
use crate::lock::LockExt;
use rusqlite::{params, types::Type, Error, Params, Result, Row};
use std::collections::HashSet;

const COLUMNS: &str = "path, folder, kind, size, modified, error, facts_json";

fn entry(row: &Row<'_>) -> Result<Entry> {
    let kind: String = row.get(2)?;
    let facts: String = row.get(6)?;
    Ok(Entry {
        path: row.get(0)?,
        folder: row.get(1)?,
        kind: EntryKind::from_name(&kind)
            .ok_or_else(|| Error::InvalidColumnType(2, "kind".to_string(), Type::Text))?,
        size: row.get::<_, i64>(3)? as u64,
        modified: row.get(4)?,
        error: row.get(5)?,
        facts: serde_json::from_str(&facts)
            .map_err(|e| Error::FromSqlConversionFailure(6, Type::Text, e.into()))?,
    })
}

impl Db {
    fn tidy_entries(&self, filter: &str, values: impl Params) -> Result<Vec<Entry>> {
        let conn = self.read();
        let mut stmt =
            conn.prepare_cached(&format!("SELECT {COLUMNS} FROM tidy_files WHERE {filter}"))?;
        let rows = stmt.query_map(values, entry)?;
        rows.collect()
    }

    fn tidy_texts(&self, sql: &str) -> Result<Vec<String>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(sql)?;
        let rows = stmt.query_map([], |row| row.get(0))?;
        rows.collect()
    }

    pub fn tidy_folder(&self, folder: &str) -> Result<Vec<Entry>> {
        self.tidy_entries("folder = ?1 ORDER BY path", params![folder])
    }

    pub fn tidy_file(&self, path: &str) -> Result<Option<Entry>> {
        Ok(self.tidy_entries("path = ?1", params![path])?.pop())
    }

    pub fn tidy_album(&self, album_key: &str) -> Result<Vec<Entry>> {
        self.tidy_entries("album_key = ?1 ORDER BY path", params![album_key])
    }

    pub fn tidy_song(&self, song_key: &str) -> Result<Vec<Entry>> {
        self.tidy_entries("song_key = ?1 ORDER BY path", params![song_key])
    }

    pub fn tidy_folders(&self) -> Result<Vec<String>> {
        self.tidy_texts("SELECT DISTINCT folder FROM tidy_files ORDER BY folder")
    }

    /// Albums whose files do not all name them the same way.
    pub fn tidy_split_albums(&self) -> Result<Vec<String>> {
        self.tidy_texts(
            "SELECT album_key FROM tidy_files WHERE album_key IS NOT NULL
             GROUP BY album_key HAVING COUNT(DISTINCT spelling) > 1 ORDER BY MIN(path)",
        )
    }

    /// Recordings that more than one file holds.
    pub fn tidy_repeated_songs(&self) -> Result<Vec<String>> {
        self.tidy_texts(
            "SELECT song_key FROM tidy_files WHERE song_key IS NOT NULL
             GROUP BY song_key HAVING COUNT(*) > 1 ORDER BY MIN(path)",
        )
    }

    pub fn tidy_track_count(&self) -> Result<u64> {
        self.read().query_row_cached(
            "SELECT COUNT(*) FROM tidy_files WHERE kind = 'track'",
            [],
            |row| row.get::<_, i64>(0).map(|n| n as u64),
        )
    }

    /// Brings one folder up to date: `read` are the files that changed, `gone` the ones that left.
    pub fn save_tidy_folder(&self, read: &[(Entry, Keys)], gone: &[String]) -> Result<()> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        for path in gone {
            tx.prepare_cached("DELETE FROM tidy_files WHERE path = ?1")?
                .execute(params![path])?;
        }
        for (entry, keys) in read {
            let facts = serde_json::to_string(&entry.facts)
                .map_err(|e| Error::ToSqlConversionFailure(e.into()))?;
            tx.prepare_cached(
                "INSERT OR REPLACE INTO tidy_files
                     (path, folder, kind, size, modified, error, facts_json, album_key, spelling, song_key)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?
            .execute(params![
                entry.path,
                entry.folder,
                entry.kind.as_str(),
                entry.size as i64,
                entry.modified,
                entry.error,
                facts,
                keys.album,
                keys.spelling,
                keys.song
            ])?;
        }
        tx.commit()
    }

    /// Forgets the folders a whole walk did not come across.
    pub fn keep_tidy_folders(&self, seen: &HashSet<String>) -> Result<()> {
        let left: Vec<String> = self
            .tidy_folders()?
            .into_iter()
            .filter(|folder| !seen.contains(folder))
            .collect();
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        for folder in left {
            tx.execute_cached("DELETE FROM tidy_files WHERE folder = ?1", params![folder])?;
        }
        tx.commit()
    }
}
