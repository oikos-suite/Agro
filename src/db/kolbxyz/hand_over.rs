//! What was made here between two people before the kolbxyz account could hear of it.
//!
//! From before the account kept friends, or from before one of the two had an account there. It is
//! told to the account once, and from then on the account decides. See [`super::friends`].

use super::*;
use crate::db::social::FriendState;
use crate::lock::LockExt;
use rusqlite::{params, Connection, Result};

/// Something between two people the account has yet to hear of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HandOver {
    pub by: String,
    pub by_subject: String,
    pub other: String,
    pub other_subject: String,
    pub state: FriendState,
    /// When they became friends, in milliseconds like every time over there.
    pub since: Option<i64>,
}

impl Db {
    /// What was made here between people who now both have a kolbxyz account, the oldest first.
    /// `between` asks for two people only.
    pub fn friends_to_hand_over(
        &self,
        between: Option<(&str, &str)>,
        limit: usize,
    ) -> Result<Vec<HandOver>> {
        let (one, two) = between.map_or((None, None), |(a, b)| (Some(a.trim()), Some(b.trim())));
        let conn = self.read();
        // A friendship is two rows and one thing to say. The later row is from when it was accepted.
        let mut stmt = conn.prepare(
            "SELECT lower(me.username), mine.subject, lower(them.username), theirs.subject, f.state,
                    (SELECT max(both.created_at) FROM friendships both
                      WHERE f.state = 'accepted'
                        AND (both.user_id, both.friend_id) IN
                            ((f.user_id, f.friend_id), (f.friend_id, f.user_id)))
               FROM friendships f
               JOIN users me ON me.username = f.user_id COLLATE NOCASE
               JOIN kolbxyz_links mine ON mine.user_id = me.id AND mine.standing = 'active'
               JOIN users them ON them.username = f.friend_id COLLATE NOCASE
               JOIN kolbxyz_links theirs ON theirs.user_id = them.id
                                        AND theirs.standing IN ('active', 'suspended')
              WHERE f.at_kolbxyz = 0
                AND (f.state <> 'accepted' OR f.user_id < f.friend_id)
                AND (?1 IS NULL OR (me.username = ?1 COLLATE NOCASE AND them.username = ?2 COLLATE NOCASE)
                                OR (me.username = ?2 COLLATE NOCASE AND them.username = ?1 COLLATE NOCASE))
              ORDER BY f.created_at LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![one, two, limit as i64], |row| {
            Ok(HandOver {
                by: row.get(0)?,
                by_subject: row.get(1)?,
                other: row.get(2)?,
                other_subject: row.get(3)?,
                state: FriendState::parse(&row.get::<_, String>(4)?),
                since: row
                    .get::<_, Option<String>>(5)?
                    .and_then(|at| in_millis(&at)),
            })
        })?;
        rows.collect()
    }

    /// Records that the account has heard of this, whatever it made of it: from now on it decides.
    pub fn friend_handed_over(&self, it: &HandOver) -> Result<()> {
        self.conn.lock_recover().execute(
            "UPDATE friendships SET at_kolbxyz = 1
              WHERE (user_id = ?1 COLLATE NOCASE AND friend_id = ?2 COLLATE NOCASE)
                 OR (user_id = ?2 COLLATE NOCASE AND friend_id = ?1 COLLATE NOCASE
                     AND state = 'accepted')",
            params![it.by, it.other],
        )?;
        Ok(())
    }
}

fn in_millis(at: &str) -> Option<i64> {
    let at = chrono::DateTime::parse_from_rfc3339(at).ok()?;
    Some(at.timestamp_millis())
}

/// Has a person's friends handed over again, to the next kolbxyz account they turn out to have.
/// Everybody's, when no `username` is given.
///
/// Requests made in other services are not this server's to hand over, and go with the account.
pub(super) fn friends_are_ours_again(conn: &Connection, username: Option<&str>) -> Result<()> {
    let theirs = "(?1 IS NULL OR user_id = ?1 COLLATE NOCASE OR friend_id = ?1 COLLATE NOCASE)";
    for change in [
        format!("DELETE FROM friendships WHERE asked_elsewhere = 1 AND {theirs}"),
        format!("UPDATE friendships SET at_kolbxyz = 0 WHERE {theirs}"),
    ] {
        conn.execute(&change, params![username.map(str::trim)])?;
    }
    Ok(())
}
