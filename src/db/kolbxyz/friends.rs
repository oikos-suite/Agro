//! The copy kept here of who is whose friend at the kolbxyz account.
//!
//! Friendships between two people who both have a kolbxyz account belong to that account, and are
//! the same in every service. `friendships` goes on being what every read here asks, so this keeps
//! it like the account's: [`Db::apply_kolbxyz_friends`] writes down what the account says of one
//! person. A row whose `at_kolbxyz` is 0 was made here and the account does not know of it: it is
//! handed over ([`super::hand_over`]) before anything else is believed about those two. A
//! friendship with somebody who has no kolbxyz account stays that way, and stays Agro's.

use super::*;
use crate::db::cached::CachedStatements;
use crate::db::social::FriendState;
use crate::lock::LockExt;
use rusqlite::{params, Connection, OptionalExtension, Result};
use std::collections::{HashMap, HashSet};

mod pair;
use pair::{what_happened, Pair, Row, Says};

/// What the account says of one person: four lists of people, by the ids it knows them here by.
///
/// Only their own side of it. That somebody blocked them is in that other person's lists.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Deserialize)]
pub struct Friends {
    pub friends: Vec<String>,
    /// Those waiting for this person's answer.
    pub asked: Vec<String>,
    /// Those this person asked here and waits for. Not those they asked in another service.
    pub asking: Vec<String>,
    pub blocked: Vec<String>,
}

/// What came of it between two people, by username, for whoever is to be told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FriendNews {
    Asked {
        by: String,
        of: String,
        /// In another service, so that whoever asked is not shown it here.
        elsewhere: bool,
    },
    /// `yes` came from the one who had been asked, when one had.
    Friends {
        yes: Option<String>,
        both: Vec<String>,
    },
    /// Friends or a request no more. `told` are those who were shown it.
    Apart { told: Vec<String> },
}

impl Db {
    /// Whether the account keeps friends for this server. One that is older does not, and then
    /// they all stay here.
    pub fn kolbxyz_keeps_friends(&self) -> Result<bool> {
        Ok(self.state::<i64>("friends")?.is_some())
    }

    pub fn set_kolbxyz_keeps_friends(&self, keeps: bool) -> Result<()> {
        self.set_state("friends", keeps.then_some(1))
    }

    /// Who two people are over there, when what is between them belongs there.
    pub fn kolbxyz_pair(&self, by: &str, other: &str) -> Result<Option<(String, String)>> {
        if !self.kolbxyz_keeps_friends()? {
            return Ok(None);
        }
        self.read()
            .query_row_cached(
                "SELECT mine.subject, theirs.subject
                   FROM kolbxyz_links mine JOIN users me ON me.id = mine.user_id,
                        kolbxyz_links theirs JOIN users them ON them.id = theirs.user_id
                  WHERE me.username = ?1 COLLATE NOCASE AND mine.standing = 'active'
                    AND them.username = ?2 COLLATE NOCASE
                    AND theirs.standing IN ('active', 'suspended')",
                params![by.trim(), other.trim()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
    }

    /// Writes down what the account says of one person's friends, and answers what changed.
    ///
    /// Whoever the account has deleted or does not know is left alone, like everything else of
    /// theirs: it goes when they are erased, and comes back if they do.
    pub fn apply_kolbxyz_friends(&self, subject: &str, says: &Friends) -> Result<Vec<FriendNews>> {
        let mut conn = self.conn.lock_recover();
        let tx = conn.transaction()?;
        let people = people(&tx)?;
        let Some(me) = people.get(subject).cloned() else {
            return Ok(Vec::new());
        };
        let known: HashSet<&String> = people.values().collect();
        let (pairs, not_yet) = pairs_of(&tx, &me)?;

        let mut said: HashMap<&String, Says> = HashMap::new();
        for (list, what) in [
            (&says.friends, Says::Friend),
            (&says.asked, Says::Asked),
            (&says.asking, Says::Asking),
            (&says.blocked, Says::Blocked),
        ] {
            said.extend(list.iter().filter_map(|id| Some((people.get(id)?, what))));
        }

        let others: HashSet<&String> = said.keys().copied().chain(pairs.keys()).collect();
        let mut news = Vec::new();
        for other in others {
            if !known.contains(other) || not_yet.contains(other) || *other == me {
                continue;
            }
            let before = pairs.get(other).copied().unwrap_or_default();
            let after = before.after(said.get(other).copied().unwrap_or(Says::Nothing));
            if before == after {
                continue;
            }
            put(&tx, &me, other, after.mine)?;
            put(&tx, other, &me, after.theirs)?;
            if before.are_friends() && !after.are_friends() {
                part(&tx, &me, other)?;
            }
            news.extend(what_happened(&me, other, before, after));
        }
        tx.commit()?;
        Ok(news)
    }
}

/// Everybody the account knows, by the id it knows them by.
fn people(conn: &Connection) -> Result<HashMap<String, String>> {
    let mut stmt = conn.prepare_cached(
        "SELECT l.subject, lower(u.username) FROM kolbxyz_links l JOIN users u ON u.id = l.user_id
          WHERE l.standing IN ('active', 'suspended')",
    )?;
    let rows = stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

/// What `me` has with each other person, and with whom some of it is yet to be handed over.
fn pairs_of(conn: &Connection, me: &str) -> Result<(HashMap<String, Pair>, HashSet<String>)> {
    let mut stmt = conn.prepare_cached(
        "SELECT lower(friend_id), 1, state, at_kolbxyz, asked_elsewhere FROM friendships
          WHERE user_id = ?1 COLLATE NOCASE
         UNION ALL
         SELECT lower(user_id), 0, state, at_kolbxyz, asked_elsewhere FROM friendships
          WHERE friend_id = ?1 COLLATE NOCASE",
    )?;
    let mut rows = stmt.query(params![me])?;
    let (mut pairs, mut not_yet) = (HashMap::<String, Pair>::new(), HashSet::new());
    while let Some(row) = rows.next()? {
        let other: String = row.get(0)?;
        let one = Some(Row {
            state: FriendState::parse(&row.get::<_, String>(2)?),
            elsewhere: row.get(4)?,
        });
        if !row.get::<_, bool>(3)? {
            not_yet.insert(other.clone());
        }
        let pair = pairs.entry(other).or_default();
        match row.get::<_, bool>(1)? {
            true => pair.mine = one,
            false => pair.theirs = one,
        }
    }
    Ok((pairs, not_yet))
}

fn put(conn: &Connection, from: &str, to: &str, row: Option<Row>) -> Result<()> {
    match row {
        Some(row) => conn.execute_cached(
            "INSERT INTO friendships
                    (user_id, friend_id, state, created_at, at_kolbxyz, asked_elsewhere)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)
             ON CONFLICT (user_id, friend_id)
             DO UPDATE SET state = excluded.state, created_at = excluded.created_at,
                           asked_elsewhere = excluded.asked_elsewhere
                     WHERE state <> excluded.state OR asked_elsewhere <> excluded.asked_elsewhere",
            params![
                from,
                to,
                row.state.as_str(),
                chrono::Utc::now().to_rfc3339(),
                row.elsewhere
            ],
        )?,
        None => conn.execute_cached(
            "DELETE FROM friendships
              WHERE user_id = ?1 COLLATE NOCASE AND friend_id = ?2 COLLATE NOCASE",
            params![from, to],
        )?,
    };
    Ok(())
}

/// Ends what only friends may have going on.
fn part(conn: &Connection, one: &str, other: &str) -> Result<()> {
    conn.execute_cached(
        "DELETE FROM listen_along
          WHERE (listener_id = ?1 COLLATE NOCASE AND host_id = ?2 COLLATE NOCASE)
             OR (listener_id = ?2 COLLATE NOCASE AND host_id = ?1 COLLATE NOCASE)",
        params![one, other],
    )?;
    Db::forget_presence_between_in(conn, one, other)?;
    Ok(())
}
