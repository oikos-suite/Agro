//! What this server keeps about people who sign in with a kolbxyz account. See [`crate::kolbxyz`].
//!
//! Six things: which person an account belongs to ([`links`]), who they are ([`people`]), how they
//! stand ([`standing`]), who their friends are ([`friends`], [`hand_over`]), the sign-ins their
//! devices came from ([`sessions`]), and where the conversation with the kolbxyz account has got to
//! ([`state`]).

use crate::db::Db;

mod friends;
mod hand_over;
mod links;
mod people;
mod sessions;
mod standing;
mod state;
#[cfg(test)]
mod tests;

pub use friends::{FriendNews, Friends};
pub use hand_over::HandOver;
pub(crate) use people::{SHOWN_NAME, SHOWN_PICTURE};
pub use sessions::Session;

/// Why an account is closed for a reason that is not the administrator's, as a column over `users`.
///
/// Null when it is not. Read wherever an account's state is, so that no path can forget it: a
/// person kolbxyz has suspended, or a closing date that passed before the account was claimed.
pub(crate) const HOLD: &str = "CASE
    WHEN EXISTS (SELECT 1 FROM kolbxyz_links l
                  WHERE l.user_id = users.id AND l.standing <> 'active') THEN 'suspended'
    WHEN NOT EXISTS (SELECT 1 FROM kolbxyz_links l WHERE l.user_id = users.id)
     AND EXISTS (SELECT 1 FROM kolbxyz_state s
                  WHERE s.key = 'link_by' AND s.value <= unixepoch()) THEN 'unlinked'
    END";

/// Leaves out whoever kolbxyz has suspended, for the lists other people see.
pub(crate) const NOT_HELD: &str =
    "NOT IN (SELECT user_id FROM kolbxyz_links WHERE standing <> 'active')";

/// Someone as the kolbxyz account describes them.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Person {
    /// The same every time, and known to this server only. The one thing treated as identity.
    pub id: String,
    /// What they are called over there, and so everywhere here. It can change, so nothing is ever
    /// filed under it.
    pub username: String,
    /// Their animal, as an address.
    #[serde(default)]
    pub picture: Option<String>,
    pub look: Look,
    /// The language they chose for every kolbxyz service, such as `fr`. `None` until they choose
    /// one, and from an account service that keeps none.
    #[serde(default)]
    pub language: Option<String>,
}

/// How a person has chosen to be drawn. Always complete: what they left open is already decided.
#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct Look {
    pub animal: String,
    /// Which of that animal's coats, from 0.
    pub coat: i64,
    pub planet: String,
    /// The planet's page colour, for whoever does not know that planet.
    pub colour: String,
}

#[cfg(test)]
impl Person {
    pub fn for_tests(id: &str, name: &str) -> Self {
        Self {
            id: id.into(),
            username: name.into(),
            picture: Some("https://account.example/pics/a-fox.webp".into()),
            look: Look {
                animal: "fox".into(),
                coat: 0,
                planet: "meadow".into(),
                colour: "#cdeefa".into(),
            },
            language: None,
        }
    }
}

/// How a person stands with the kolbxyz account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Active,
    /// `until` is when to ask again, in seconds since 1970, for a suspension that ends by itself.
    Suspended {
        until: Option<i64>,
    },
    Deleted,
    /// The kolbxyz account does not know them. Not a deletion: its database may have gone back to
    /// an older copy, so nothing here is erased.
    Unknown,
}

impl Standing {
    pub fn as_str(self) -> &'static str {
        match self {
            Standing::Active => "active",
            Standing::Suspended { .. } => "suspended",
            Standing::Deleted => "deleted",
            Standing::Unknown => "unknown",
        }
    }

    fn until(self) -> Option<i64> {
        match self {
            Standing::Suspended { until } => until,
            _ => None,
        }
    }
}

/// A link as its owner sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Link {
    pub subject: String,
    pub name: String,
    pub linked_at: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkRefused {
    /// That person already has an account here.
    PersonTaken,
    /// That account already belongs to somebody.
    AccountTaken,
    NoSuchAccount,
    Database(String),
}

impl From<rusqlite::Error> for LinkRefused {
    fn from(error: rusqlite::Error) -> Self {
        LinkRefused::Database(error.to_string())
    }
}
