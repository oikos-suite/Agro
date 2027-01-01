//! The kolbxyz sign-ins that devices here came from.

use super::*;
use crate::credentials::hash_token;
use crate::db::cached::CachedStatements;
use crate::db::identity::insert_device_token;
use crate::lock::LockExt;
use rusqlite::{params, Result};

/// The kolbxyz account forgets a sign-in nobody has used for 90 days. Asking counts as using it, so
/// each is asked about daily for as long as a device here depends on it.
const ASK_EVERY_SECS: i64 = 24 * 3600;

const RESCUE_LASTS: chrono::Duration = chrono::Duration::hours(1);

/// One sign-in, with the token that asks about it still sealed.
#[derive(Clone, Debug)]
pub struct Session {
    pub id: String,
    pub token_sealed: String,
}

impl Db {
    /// Keeps a sign-in and mints the device token that lives as long as it does.
    ///
    /// `proved_until` is how long the passkey used at sign-in counts for something grave. See
    /// [`Self::kolbxyz_must_confirm`].
    pub fn open_kolbxyz_session(
        &self,
        username: &str,
        label: &str,
        token_sealed: &str,
        proved_until: Option<i64>,
    ) -> Result<String> {
        let id = uuid::Uuid::new_v4().to_string();
        let mut conn = self.conn.lock_recover();
        // Together, because a sign-in no device depends on is one to close.
        let tx = conn.transaction()?;
        let token = insert_device_token(&tx, username, label)?;
        tx.execute_cached(
            "INSERT INTO kolbxyz_sessions (id, token_sealed, asked_at) VALUES (?1, ?2, 0)",
            params![id, token_sealed],
        )?;
        tx.execute_cached(
            "UPDATE app_passwords SET kolbxyz_session = ?2, proved_until = ?3 WHERE token = ?1",
            params![hash_token(&token), id, proved_until],
        )?;
        tx.commit()?;
        Ok(token)
    }

    /// Mints a token for a device set up from another one, which ends when that one's sign-in does.
    ///
    /// Only the sign-in is passed on, never the proof of a passkey: whoever holds the new device is
    /// not known to be the person who used it.
    pub fn mint_device_token_from(
        &self,
        username: &str,
        label: &str,
        parent_hash: &str,
    ) -> Result<String> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let token = insert_device_token(&tx, username, label)?;
        tx.execute_cached(
            "UPDATE app_passwords
                SET kolbxyz_session = (SELECT kolbxyz_session FROM app_passwords WHERE token = ?2)
              WHERE token = ?1",
            params![hash_token(&token), parent_hash],
        )?;
        tx.commit()?;
        Ok(token)
    }

    /// Mints the one-hour session of `agro admin-link`, or `None` for anyone but an administrator.
    ///
    /// It counts as proved, and what kolbxyz says of its owner does not close it: this is the way in
    /// for when kolbxyz cannot be asked, or no longer knows the person who runs this server. What
    /// Agro itself decided still does.
    pub fn mint_rescue_token(&self, username: &str) -> Result<Option<String>> {
        if !self.account(username)?.is_some_and(|a| a.is_admin()) {
            return Ok(None);
        }
        let until = chrono::Utc::now() + RESCUE_LASTS;
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let token = insert_device_token(&tx, username, "admin-link")?;
        tx.execute_cached(
            "UPDATE app_passwords SET rescue = 1, expires_at = ?2, proved_until = ?3
              WHERE token = ?1",
            params![hash_token(&token), until.to_rfc3339(), until.timestamp()],
        )?;
        tx.commit()?;
        Ok(Some(token))
    }

    /// Forgets a sign-in and every device that came from it. Returns how many devices.
    pub fn end_kolbxyz_session(&self, id: &str) -> Result<usize> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let devices = tx.execute_cached(
            "DELETE FROM app_passwords WHERE kolbxyz_session = ?1",
            params![id],
        )?;
        tx.execute_cached("DELETE FROM kolbxyz_sessions WHERE id = ?1", params![id])?;
        tx.commit()?;
        Ok(devices)
    }

    /// Records that a sign-in was asked about just now and still stands.
    pub fn kolbxyz_session_stands(&self, id: &str) -> Result<()> {
        self.conn.lock_recover().execute_cached(
            "UPDATE kolbxyz_sessions SET asked_at = ?2 WHERE id = ?1",
            params![id, chrono::Utc::now().timestamp()],
        )?;
        Ok(())
    }

    /// The sign-ins to ask about: whoever's changed, and those not asked about for a day.
    pub fn kolbxyz_sessions_to_ask(&self, now: i64, limit: usize) -> Result<Vec<Session>> {
        self.sessions_where(
            "asked_at <= ?1 ORDER BY asked_at LIMIT ?2",
            params![now - ASK_EVERY_SECS, limit as i64],
        )
    }

    /// The sign-ins no device depends on any more, however the last one was let go.
    pub fn unused_kolbxyz_sessions(&self) -> Result<Vec<Session>> {
        self.sessions_where(
            "id NOT IN (SELECT kolbxyz_session FROM app_passwords
                         WHERE kolbxyz_session IS NOT NULL)",
            params![],
        )
    }

    fn sessions_where(&self, rest: &str, params: impl rusqlite::Params) -> Result<Vec<Session>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT id, token_sealed FROM kolbxyz_sessions WHERE {rest}"
        ))?;
        let rows = stmt.query_map(params, |row| {
            Ok(Session {
                id: row.get(0)?,
                token_sealed: row.get(1)?,
            })
        })?;
        rows.collect()
    }
}
