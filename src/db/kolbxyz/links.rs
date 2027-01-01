//! Which person an account belongs to.

use super::hand_over::friends_are_ours_again;
use super::*;
use crate::db::cached::CachedStatements;
use crate::db::identity::Account;
use crate::lock::LockExt;
use rusqlite::{params, Connection, OptionalExtension, Result};

impl Db {
    /// The account this person has here, if any.
    pub fn account_for_kolbxyz(&self, subject: &str) -> Result<Option<Account>> {
        let username: Option<String> = self
            .read()
            .query_row_cached(
                "SELECT u.username FROM kolbxyz_links l JOIN users u ON u.id = l.user_id
                  WHERE l.subject = ?1",
                params![subject],
                |row| row.get(0),
            )
            .optional()?;
        match username {
            Some(name) => self.account(&name),
            None => Ok(None),
        }
    }

    pub fn kolbxyz_link(&self, username: &str) -> Result<Option<Link>> {
        self.read()
            .query_row_cached(
                "SELECT l.subject, l.name, l.linked_at FROM kolbxyz_links l
                   JOIN users u ON u.id = l.user_id
                  WHERE u.username = ?1 COLLATE NOCASE",
                params![username.trim()],
                |row| {
                    Ok(Link {
                        subject: row.get(0)?,
                        name: row.get(1)?,
                        linked_at: row.get(2)?,
                    })
                },
            )
            .optional()
    }

    /// Every link, as username, kolbxyz name and standing.
    pub fn kolbxyz_links(&self) -> Result<Vec<(String, String, String)>> {
        let conn = self.read();
        let mut stmt = conn.prepare_cached(
            "SELECT u.username, l.name, l.standing FROM kolbxyz_links l
               JOIN users u ON u.id = l.user_id ORDER BY u.username",
        )?;
        let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
        rows.collect()
    }

    /// Ties an account to a person. Whoever calls this has seen proof of both.
    ///
    /// An account belongs to one person for good, with one way out: when kolbxyz no longer has that
    /// person, the account's own passphrase may give it to another.
    pub fn link_kolbxyz(&self, username: &str, person: &Person) -> Result<(), LinkRefused> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let user_id: String = tx
            .query_row_cached(
                "SELECT id FROM users WHERE username = ?1 COLLATE NOCASE",
                params![username.trim()],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(LinkRefused::NoSuchAccount)?;
        let standing: Option<String> = tx
            .query_row_cached(
                "SELECT standing FROM kolbxyz_links WHERE user_id = ?1",
                params![user_id],
                |row| row.get(0),
            )
            .optional()?;
        match standing.as_deref() {
            None => {}
            Some("deleted" | "unknown") => {
                tx.execute_cached(
                    "DELETE FROM kolbxyz_links WHERE user_id = ?1",
                    params![user_id],
                )?;
                friends_are_ours_again(&tx, Some(username))?;
            }
            Some(_) => return Err(LinkRefused::AccountTaken),
        }
        insert_link(&tx, &user_id, person)?;
        tx.commit()?;
        Ok(())
    }

    /// Whether the administrator lets this account in, whatever kolbxyz has to say about it.
    pub fn may_link_kolbxyz(&self, username: &str) -> Result<bool> {
        self.read().query_row_cached(
            "SELECT EXISTS (SELECT 1 FROM users
                             WHERE username = ?1 COLLATE NOCASE AND state = 'active')",
            params![username.trim()],
            |row| row.get(0),
        )
    }

    /// Gives an account back to its passphrase, for someone who lost their kolbxyz account.
    ///
    /// Only from the machine itself (`agro unlink-kolbxyz`): this is the step that would let
    /// somebody else link it to themselves. The devices that came from kolbxyz go with the link.
    pub fn unlink_kolbxyz(&self, username: &str) -> Result<bool> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let owner = "(SELECT id FROM users WHERE username = ?1 COLLATE NOCASE)";
        friends_are_ours_again(&tx, Some(username))?;
        let unlinked = tx.execute_cached(
            &format!("DELETE FROM kolbxyz_links WHERE user_id = {owner}"),
            params![username.trim()],
        )?;
        tx.execute_cached(
            &format!(
                "DELETE FROM app_passwords WHERE user_id = {owner} AND kolbxyz_session IS NOT NULL"
            ),
            params![username.trim()],
        )?;
        tx.commit()?;
        Ok(unlinked > 0)
    }
}

pub(super) fn insert_link(
    conn: &Connection,
    user_id: &str,
    person: &Person,
) -> Result<(), LinkRefused> {
    let taken = conn
        .query_row_cached(
            "SELECT 1 FROM kolbxyz_links WHERE subject = ?1",
            params![person.id],
            |_| Ok(()),
        )
        .optional()?;
    if taken.is_some() {
        return Err(LinkRefused::PersonTaken);
    }
    let now = chrono::Utc::now();
    conn.execute_cached(
        "INSERT INTO kolbxyz_links
             (user_id, subject, name, picture, animal, coat, planet, colour, language,
              linked_at, standing_since, asked_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, 0)",
        params![
            user_id,
            person.id,
            person.username,
            person.picture,
            person.look.animal,
            person.look.coat,
            person.look.planet,
            person.look.colour,
            person.language,
            now.to_rfc3339(),
            now.timestamp(),
        ],
    )?;
    Ok(())
}
