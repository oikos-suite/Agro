//! The cache behind `/proxy`: upstream responses kept until their own expiry.

use crate::db::cached::CachedStatements;
use crate::lock::LockExt;
use rusqlite::{params, Result};

use super::Db;

impl Db {
    pub fn get_cached_proxy(&self, url: &str) -> Result<Option<(String, Vec<u8>)>> {
        let conn = self.read();
        let now = chrono::Utc::now().timestamp();
        let mut stmt = conn.prepare_cached(
            "SELECT headers, body FROM proxy_cache WHERE url = ?1 AND expires_at > ?2",
        )?;
        let mut rows = stmt.query(params![url, now])?;
        if let Some(row) = rows.next()? {
            Ok(Some((row.get(0)?, row.get(1)?)))
        } else {
            Ok(None)
        }
    }

    pub fn set_cached_proxy(
        &self,
        url: &str,
        headers: &str,
        body: &[u8],
        expires_at: i64,
    ) -> Result<()> {
        let conn = self.conn.lock_recover();
        conn.execute_cached(
            "INSERT OR REPLACE INTO proxy_cache (url, headers, body, expires_at) VALUES (?1, ?2, ?3, ?4)",
            params![url, headers, body, expires_at],
        )?;
        Ok(())
    }

    /// Deletes answers nobody can be served any more, then the oldest ones past `max_bytes`.
    ///
    /// Expiry alone only stopped a row being read. Every distinct address left one behind for good,
    /// so the file grew with everything anyone had ever looked up.
    pub fn sweep_proxy_cache(&self, max_bytes: i64) -> Result<usize> {
        let conn = self.conn.lock_recover();
        let expired = conn.execute_cached(
            "DELETE FROM proxy_cache WHERE expires_at <= ?1",
            params![chrono::Utc::now().timestamp()],
        )?;
        let surplus = conn.execute_cached(
            "DELETE FROM proxy_cache WHERE url IN (
                 SELECT url FROM (
                     SELECT url, SUM(LENGTH(body)) OVER (ORDER BY expires_at DESC, url) AS kept
                       FROM proxy_cache)
                  WHERE kept > ?1)",
            params![max_bytes],
        )?;
        Ok(expired + surplus)
    }
}
