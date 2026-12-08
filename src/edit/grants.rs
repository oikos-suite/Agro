//! Edit grants: proof, kept in memory, that someone signed in to the music server.
//!
//! A grant is a random token handed to the dashboard, which keeps it for the life of the tab. Only
//! its SHA-256 is stored, and only here: a restart forgets every grant, which costs one more
//! sign-in and means there is nothing on disk to steal.

use crate::lock::LockExt;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Unused for this long, a grant lapses.
pub const IDLE: Duration = Duration::from_secs(30 * 60);
/// However busy, a grant lapses after this long.
pub const LIFETIME: Duration = Duration::from_secs(12 * 60 * 60);

struct Grant {
    agro_user: String,
    server_user: String,
    issued: Instant,
    last_used: Instant,
}

#[derive(Default)]
pub struct GrantStore {
    grants: Mutex<HashMap<String, Grant>>,
}

fn digest(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

impl GrantStore {
    /// Issues a grant for `agro_user`, who proved they are `server_user` on the music server.
    pub fn issue(&self, agro_user: &str, server_user: &str) -> String {
        let mut bytes = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut bytes);
        let token = hex::encode(bytes);
        let now = Instant::now();
        let mut grants = self.grants.lock_recover();
        grants.retain(|_, g| live(g, now));
        grants.insert(
            digest(&token),
            Grant {
                agro_user: agro_user.to_string(),
                server_user: server_user.to_string(),
                issued: now,
                last_used: now,
            },
        );
        token
    }

    /// The music-server account behind `token`, if it is live and was issued to `agro_user`.
    ///
    /// Bound to the Agro account as well as to the token, so a grant copied out of one person's
    /// browser does nothing in another person's session.
    pub fn check(&self, token: &str, agro_user: &str) -> Option<String> {
        if token.is_empty() {
            return None;
        }
        self.check_at(token, agro_user, Instant::now())
    }

    pub(super) fn check_at(&self, token: &str, agro_user: &str, now: Instant) -> Option<String> {
        let mut grants = self.grants.lock_recover();
        let key = digest(token);
        let grant = grants.get_mut(&key)?;
        if !live(grant, now) {
            grants.remove(&key);
            return None;
        }
        if grant.agro_user != agro_user {
            return None;
        }
        grant.last_used = now;
        Some(grant.server_user.clone())
    }

    pub fn revoke(&self, token: &str) {
        self.grants.lock_recover().remove(&digest(token));
    }
}

fn live(grant: &Grant, now: Instant) -> bool {
    now.duration_since(grant.last_used) < IDLE && now.duration_since(grant.issued) < LIFETIME
}
