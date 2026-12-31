//! Where the conversation with the kolbxyz account has got to, and what depends on it.

use super::hand_over::friends_are_ours_again;
use super::*;
use crate::db::cached::CachedStatements;
use crate::lock::LockExt;
use rusqlite::{params, OptionalExtension, Result, Transaction};

impl Db {
    /// Whether this server delegates signing in, set at every start from its environment.
    ///
    /// Turned off, it gives everyone their passphrase back, so the date for linking goes with it.
    pub fn set_kolbxyz_on(&self, on: bool) -> Result<()> {
        if !on {
            self.set_kolbxyz_link_by(None)?;
            // And their friends are only here again, to be handed over if it is ever turned back on.
            self.set_kolbxyz_keeps_friends(false)?;
            friends_are_ours_again(&self.conn.lock_recover(), None)?;
        }
        self.set_state("on", Some(i64::from(on)))
    }

    /// The date after which an account that is not linked is not let in, or `None` for no date.
    pub fn set_kolbxyz_link_by(&self, at: Option<i64>) -> Result<()> {
        self.set_state("link_by", at)
    }

    pub fn kolbxyz_link_by(&self) -> Result<Option<i64>> {
        self.state("link_by")
    }

    /// When this server first heard from the kolbxyz account, which is what the closing date is
    /// counted from: nobody can link an account before that.
    pub fn kolbxyz_first_heard(&self) -> Result<i64> {
        if let Some(at) = self.state("first_heard")? {
            return Ok(at);
        }
        let now = chrono::Utc::now().timestamp();
        self.set_state("first_heard", Some(now))?;
        Ok(now)
    }

    /// Where to read changes from, or `None` before the first time.
    pub fn kolbxyz_cursor(&self) -> Result<Option<String>> {
        self.state("cursor")
    }

    /// Marks these people and their sign-ins to be asked about, and moves on to `next`.
    ///
    /// Together, so that a change read is a change acted on: a server stopped in between asks for
    /// the same ones again.
    pub fn kolbxyz_changed(&self, subjects: &[String], next: &str) -> Result<()> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        for subject in subjects {
            tx.execute_cached(
                "UPDATE kolbxyz_links SET asked_at = 0 WHERE subject = ?1",
                params![subject],
            )?;
            tx.execute_cached(
                "UPDATE kolbxyz_sessions SET asked_at = 0
                  WHERE id IN (SELECT a.kolbxyz_session FROM app_passwords a
                                 JOIN kolbxyz_links l ON l.user_id = a.user_id
                                WHERE l.subject = ?1)",
                params![subject],
            )?;
        }
        move_cursor(&tx, next)?;
        tx.commit()
    }

    /// The same for everybody, when this server cannot know who changed.
    pub fn kolbxyz_ask_about_everyone(&self, next: &str) -> Result<()> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        tx.execute_cached("UPDATE kolbxyz_links SET asked_at = 0", [])?;
        tx.execute_cached("UPDATE kolbxyz_sessions SET asked_at = 0", [])?;
        move_cursor(&tx, next)?;
        tx.commit()
    }

    /// Whether this device must use the passkey again before something grave.
    ///
    /// Only where it can: on a server that delegates signing in, for an account that is linked.
    pub fn kolbxyz_must_confirm(&self, username: &str, token_hash: &str) -> Result<bool> {
        self.read().query_row_cached(
            "SELECT EXISTS (SELECT 1 FROM kolbxyz_state WHERE key = 'on' AND value = 1)
                AND EXISTS (SELECT 1 FROM kolbxyz_links l JOIN users u ON u.id = l.user_id
                             WHERE u.username = ?1 COLLATE NOCASE)
                AND NOT EXISTS (SELECT 1 FROM app_passwords
                                 WHERE token = ?2 AND proved_until > unixepoch())",
            params![username, token_hash],
            |row| row.get(0),
        )
    }

    /// Records that this device's owner has just used their passkey.
    pub fn kolbxyz_proved(&self, username: &str, token_hash: &str, until: i64) -> Result<bool> {
        let changed = self.conn.lock_recover().execute_cached(
            "UPDATE app_passwords SET proved_until = ?3
              WHERE token = ?2
                AND user_id = (SELECT id FROM users WHERE username = ?1 COLLATE NOCASE)",
            params![username, token_hash, until],
        )?;
        Ok(changed > 0)
    }

    pub(super) fn state<T: rusqlite::types::FromSql>(&self, key: &str) -> Result<Option<T>> {
        self.read()
            .query_row_cached(
                "SELECT value FROM kolbxyz_state WHERE key = ?1",
                params![key],
                |row| row.get(0),
            )
            .optional()
    }

    pub(super) fn set_state(&self, key: &str, value: Option<i64>) -> Result<()> {
        let conn = self.conn.lock_recover();
        match value {
            Some(value) => conn.execute_cached(
                "INSERT OR REPLACE INTO kolbxyz_state (key, value) VALUES (?1, ?2)",
                params![key, value],
            )?,
            None => {
                conn.execute_cached("DELETE FROM kolbxyz_state WHERE key = ?1", params![key])?
            }
        };
        Ok(())
    }
}

fn move_cursor(tx: &Transaction<'_>, next: &str) -> Result<()> {
    tx.execute_cached(
        "INSERT OR REPLACE INTO kolbxyz_state (key, value) VALUES ('cursor', ?1)",
        params![next],
    )?;
    Ok(())
}
