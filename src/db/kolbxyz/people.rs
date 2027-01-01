//! Who the people are: what they are called and how they are drawn, which is not Agro's to decide.
//!
//! Every table here files people under a key, `users.username`, that devices know and that never
//! changes. For whoever has a kolbxyz account it is only a key. What is shown is what the account
//! says, and it is read where profiles are ([`SHOWN_NAME`], [`SHOWN_PICTURE`]), so that no list can
//! show one name and another list the other.

use super::links::insert_link;
use super::*;
use crate::db::cached::CachedStatements;
use crate::db::identity::{Account, AccountState, Role, Trust};
use crate::lock::LockExt;
use rusqlite::{params, Connection, OptionalExtension, Result};
use unicode_normalization::UnicodeNormalization;

/// What to call somebody, as a column over `users`.
pub(crate) const SHOWN_NAME: &str =
    "COALESCE((SELECT name FROM kolbxyz_links WHERE user_id = users.id), users.display_name)";

/// The picture of somebody, as a column over `users`.
pub(crate) const SHOWN_PICTURE: &str =
    "COALESCE((SELECT picture FROM kolbxyz_links WHERE user_id = users.id), users.avatar_url)";

impl Db {
    /// Who this account's person is over there, if it has one.
    pub fn kolbxyz_look(&self, username: &str) -> Result<Option<Person>> {
        self.read()
            .query_row_cached(
                "SELECT l.subject, l.name, l.picture, l.animal, l.coat, l.planet, l.colour, l.language
                   FROM kolbxyz_links l JOIN users u ON u.id = l.user_id
                  WHERE u.username = ?1 COLLATE NOCASE",
                params![username.trim()],
                |row| {
                    Ok(Person {
                        id: row.get(0)?,
                        username: row.get(1)?,
                        picture: row.get(2)?,
                        look: Look {
                            animal: row.get(3)?,
                            coat: row.get(4)?,
                            planet: row.get(5)?,
                            colour: row.get(6)?,
                        },
                        language: row.get(7)?,
                    })
                },
            )
            .optional()
    }

    /// Records which language a person has just chosen here, once their account has taken it.
    pub fn set_kolbxyz_language(&self, subject: &str, language: &str) -> Result<()> {
        self.conn.lock_recover().execute_cached(
            "UPDATE kolbxyz_links SET language = ?2 WHERE subject = ?1",
            params![subject, language],
        )?;
        Ok(())
    }

    /// Records what a person is called, looks like and speaks now.
    pub fn refresh_kolbxyz_person(&self, person: &Person) -> Result<()> {
        let look = &person.look;
        self.conn.lock_recover().execute_cached(
            "UPDATE kolbxyz_links
                SET name = ?2, picture = ?3, animal = ?4, coat = ?5, planet = ?6, colour = ?7,
                    language = ?8
              WHERE subject = ?1",
            params![
                person.id,
                person.username,
                person.picture,
                look.animal,
                look.coat,
                look.planet,
                look.colour,
                person.language,
            ],
        )?;
        Ok(())
    }

    /// Whether anybody could still bring over what they had here before.
    ///
    /// Everyone from before who has not, and whoever lost the kolbxyz account it was tied to but
    /// has the passphrase. Not those the administrator closed, which no passphrase claims.
    pub fn has_unclaimed_accounts(&self) -> Result<bool> {
        self.read().query_row_cached(
            "SELECT EXISTS (
                 SELECT 1 FROM users u LEFT JOIN kolbxyz_links l ON l.user_id = u.id
                  WHERE u.state = 'active'
                    AND (l.user_id IS NULL
                         OR (l.standing IN ('deleted', 'unknown') AND u.passphrase_is_usable)))",
            [],
            |row| row.get(0),
        )
    }

    /// Makes room for someone new here, theirs from the start, in one transaction: neither the
    /// account nor the link can exist without the other.
    pub fn create_kolbxyz_account(
        &self,
        state: AccountState,
        person: &Person,
    ) -> Result<Account, LinkRefused> {
        // Never shown to anybody, and never accepted: the column is not allowed to be empty.
        let passphrase = crate::passphrase::generate_passphrase();
        let hash =
            crate::credentials::hash_passphrase(&passphrase).map_err(LinkRefused::Database)?;
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let key = free_key(&tx, &person.username)?;
        let mut account =
            crate::db::identity::insert_account(&tx, &key, &hash, Role::Member, state)?;
        account.trust = Trust::New;
        tx.execute_cached(
            "UPDATE users SET trust = ?2, passphrase_is_usable = 0 WHERE id = ?1",
            params![account.id, Trust::New.as_str()],
        )?;
        insert_link(&tx, &account.id, person)?;
        tx.commit()?;
        Ok(account)
    }
}

/// A key nobody has, as close to the person's name as plain letters allow.
///
/// The number is set off by a dash because kolbxyz names hold only letters and digits: the key can
/// then never be the name of somebody else.
fn free_key(conn: &Connection, name: &str) -> Result<String> {
    let plain: String = name
        .nfkd()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_lowercase();
    let plain = match plain.as_str() {
        "" => "someone",
        plain => plain,
    };
    let mut taken =
        conn.prepare_cached("SELECT 1 FROM users WHERE username = ?1 COLLATE NOCASE")?;
    let mut key = plain.to_string();
    let mut number = 1;
    while taken.exists(params![key])? {
        number += 1;
        key = format!("{plain}-{number}");
    }
    Ok(key)
}
