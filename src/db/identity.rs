//! Accounts, roles and bearer tokens.
//!
//! A second `impl Db` block, the way [`crate::db::library`] is one, so `db.rs` does not grow another
//! few hundred lines of unrelated SQL.
//!
//! The model this replaces had exactly one kind of account. Every token could do everything, the
//! account passphrase *was* the bearer token, and both it and the device tokens were stored in the
//! clear. What lives here instead: one admin who owns the deployment, guests who can reach nothing
//! but their own data, and credentials that are hashed at rest.

use rusqlite::Result;

use crate::db::kolbxyz::HOLD;
use crate::db::Db;

/// How much spool a new guest may occupy, in bytes. Ten mebibytes — enough to stage a queue, not
/// enough to be storage.
pub const DEFAULT_GUEST_QUOTA: i64 = 10 * 1024 * 1024;

/// How stale `last_used_at` is allowed to get before a request pays to refresh it.
///
/// This used to be written on *every* authenticated request, which put a database write — under
/// the global connection mutex — in the hot path of every read. The dashboard only shows this to
/// the hour, so an hour is all the precision it needs to be worth.
const LAST_USED_REFRESH_SECS: i64 = 3600;

/// What checking a second factor concluded.
///
/// Four outcomes rather than a bool, because the caller treats them differently: a replay must not
/// read as a wrong code (it means someone is reusing a code that was already spent, which is worth
/// logging as its own thing), and "not enrolled" must not read as "accepted".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TotpOutcome {
    Accepted,
    /// A recovery code was spent. The caller records this separately: it means the authenticator is
    /// gone, or someone else has the codes.
    AcceptedRecoveryCode,
    Rejected,
    /// Arithmetically correct, but for a time step already used.
    Replayed,
    NotEnrolled,
}

impl TotpOutcome {
    pub fn is_satisfied(self) -> bool {
        matches!(
            self,
            TotpOutcome::Accepted | TotpOutcome::AcceptedRecoveryCode
        )
    }
}

/// One row of the security log, as read back for display.
#[derive(Clone, Debug)]
pub struct SecurityEvent {
    pub id: i64,
    pub at: String,
    pub user_id: Option<String>,
    pub kind: String,
    pub client_ip: Option<String>,
    pub device_label: Option<String>,
    pub detail: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Owns the deployment: the library, the settings, and every other account.
    Admin,
    /// A guest. Their own queue, their own friends, and nothing else.
    Member,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Admin => "admin",
            Role::Member => "member",
        }
    }

    /// Anything that is not exactly `admin` is a member.
    ///
    /// Deliberately not a round-trip of [`Self::as_str`]: a corrupt or unrecognised value in the
    /// column must fall to the *least* privileged reading, never to the most.
    pub fn parse(raw: &str) -> Self {
        if raw.trim().eq_ignore_ascii_case("admin") {
            Role::Admin
        } else {
            Role::Member
        }
    }

    pub fn is_admin(self) -> bool {
        matches!(self, Role::Admin)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccountState {
    /// Invited and registered, but not yet let in by the admin.
    Pending,
    Active,
    /// Was active; the admin took it away. Distinct from deletion so the history survives.
    Suspended,
    /// Active, on a server that signs in with kolbxyz and past the date for linking to it.
    ///
    /// Worked out from the two when the account is read, never stored: [`Self::parse`] does not
    /// know it. See [`crate::db::kolbxyz::HOLD`].
    Unlinked,
}

impl AccountState {
    pub fn as_str(self) -> &'static str {
        match self {
            AccountState::Pending => "pending",
            AccountState::Active => "active",
            AccountState::Suspended => "suspended",
            AccountState::Unlinked => "unlinked",
        }
    }

    /// Unrecognised values read as `Suspended`, for the same reason [`Role::parse`] falls to
    /// `Member`: an unreadable state must not be an open door.
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => AccountState::Active,
            "pending" => AccountState::Pending,
            _ => AccountState::Suspended,
        }
    }

    pub fn is_active(self) -> bool {
        matches!(self, AccountState::Active)
    }
}

/// How much of what costs the server something an account may use.
///
/// Changed by an administrator and by nothing else: an account that earned it by waiting would be
/// worth creating in advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// Created by its owner through kolbxyz. Low limits on the relay, the proxy and public links.
    New,
    Trusted,
}

impl Trust {
    pub fn as_str(self) -> &'static str {
        match self {
            Trust::New => "new",
            Trust::Trusted => "trusted",
        }
    }

    /// Anything unrecognised is the lower of the two, as with [`Role::parse`].
    pub fn parse(raw: &str) -> Self {
        if raw == "trusted" {
            Trust::Trusted
        } else {
            Trust::New
        }
    }
}

/// An account as the authorization layer needs to see it.
#[derive(Clone, Debug)]
pub struct Account {
    pub id: String,
    pub username: String,
    pub role: Role,
    pub state: AccountState,
    pub trust: Trust,
    /// `0` means unlimited, which is what the admin has.
    pub quota_bytes: i64,
    pub can_archive: bool,
    pub show_now_playing: bool,
    pub show_stats: bool,
}

impl Account {
    pub fn is_admin(&self) -> bool {
        self.role.is_admin()
    }

    pub fn can_archive(&self) -> bool {
        self.role.is_admin() || self.can_archive
    }

    /// The admin is never capped. A quota on the person who owns the disk is theatre.
    pub fn effective_quota(&self) -> Option<i64> {
        if self.role.is_admin() || self.quota_bytes <= 0 {
            None
        } else {
            Some(self.quota_bytes)
        }
    }
}

/// The columns [`account_from_row`] reads, from `users`. `hold` is [`HOLD`], or what stands for it.
fn account_columns(hold: &str) -> String {
    format!(
        "id, username, role, state, quota_bytes, show_now_playing, show_stats, \
         COALESCE(can_archive, 0), trust, {hold}"
    )
}

/// What an account's state comes to, once whatever else can close it is counted.
fn effective_state(stored: &str, hold: Option<&str>) -> AccountState {
    match (AccountState::parse(stored), hold) {
        // Whoever is not let in anyway is told that, rather than sent off to link an account.
        (AccountState::Active, Some("unlinked")) => AccountState::Unlinked,
        (AccountState::Active, Some(_)) => AccountState::Suspended,
        (stored, _) => stored,
    }
}

fn account_from_row(row: &rusqlite::Row<'_>) -> Result<Account> {
    Ok(Account {
        id: row.get(0)?,
        username: row.get(1)?,
        role: Role::parse(&row.get::<_, String>(2)?),
        state: effective_state(
            &row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(9)?.as_deref(),
        ),
        trust: Trust::parse(&row.get::<_, String>(8)?),
        quota_bytes: row.get(4)?,
        show_now_playing: row.get::<_, i64>(5)? != 0,
        show_stats: row.get::<_, i64>(6)? != 0,
        can_archive: row.get::<_, i64>(7)? != 0,
    })
}

mod accounts;
pub(crate) use accounts::insert_account;
mod events;
mod export;
mod federated;
mod lifetime;
use lifetime::{token_has_expired, token_idle_days, token_ttl_days};
mod settings;
#[cfg(test)]
mod tests;
mod tokens;
pub(crate) use tokens::insert_device_token;
mod totp;
mod vault;
