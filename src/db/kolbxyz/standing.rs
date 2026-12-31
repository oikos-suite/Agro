//! How each person stands with the kolbxyz account, as last heard.

use super::*;
use crate::db::cached::CachedStatements;
use crate::lock::LockExt;
use rusqlite::{params, OptionalExtension, Result};

impl Db {
    /// Records that a person has just signed in, and has them asked about again.
    ///
    /// Asked about, because whatever happened between their sign-in and this row went unheard.
    pub fn kolbxyz_arrived(&self, person: &Person) -> Result<()> {
        self.refresh_kolbxyz_person(person)?;
        self.set_kolbxyz_standing(&person.id, Standing::Active)?;
        self.kolbxyz_ask_about(&person.id)
    }

    /// Has somebody asked about in the next round.
    pub fn kolbxyz_ask_about(&self, subject: &str) -> Result<()> {
        self.conn.lock_recover().execute_cached(
            "UPDATE kolbxyz_links SET asked_at = 0 WHERE subject = ?1",
            params![subject],
        )?;
        Ok(())
    }

    /// Records how a person stands and that they were asked about just now. Says whether it changed.
    pub fn set_kolbxyz_standing(&self, subject: &str, standing: Standing) -> Result<bool> {
        let now = chrono::Utc::now().timestamp();
        let conn = self.conn.lock_recover();
        let before: Option<String> = conn
            .query_row_cached(
                "SELECT standing FROM kolbxyz_links WHERE subject = ?1",
                params![subject],
                |row| row.get(0),
            )
            .optional()?;
        conn.execute_cached(
            "UPDATE kolbxyz_links
                SET standing_since = CASE WHEN standing = ?2 THEN standing_since ELSE ?4 END,
                    standing = ?2, standing_until = ?3, asked_at = ?4
              WHERE subject = ?1",
            params![subject, standing.as_str(), standing.until(), now],
        )?;
        Ok(before.is_some_and(|before| before != standing.as_str()))
    }

    /// The people to ask about: whoever changed, and whoever's suspension should have ended.
    pub fn kolbxyz_people_to_ask(&self, now: i64, limit: usize) -> Result<Vec<String>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT subject FROM kolbxyz_links
              WHERE asked_at = 0 OR (standing_until IS NOT NULL AND standing_until <= ?1)
              ORDER BY asked_at LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![now, limit as i64], |row| row.get(0))?;
        rows.collect()
    }

    /// The accounts of people deleted before `then`, whose data is due to go.
    pub fn kolbxyz_deleted_before(&self, then: i64) -> Result<Vec<String>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT u.username FROM kolbxyz_links l JOIN users u ON u.id = l.user_id
              WHERE l.standing = 'deleted' AND l.standing_since < ?1",
        )?;
        let rows = stmt.query_map(params![then], |row| row.get(0))?;
        rows.collect()
    }
}
