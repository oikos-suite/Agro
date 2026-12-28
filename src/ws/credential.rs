//! Letting go of a socket whose credential stops being valid.
//!
//! A request proves who it is every time. A socket proves it once and can then stay open for weeks,
//! so without this a suspended account, a deleted one or a revoked device kept receiving everything
//! until it happened to disconnect.

use super::*;
use crate::db::Db;
use tokio::time::MissedTickBehavior;

/// How often a socket checks on its own, whatever it is told.
///
/// The announcement is what makes a suspension immediate. This is what makes it certain: a token
/// that expires is nobody's action, and a change made by a path that forgot to announce itself is
/// still noticed.
pub(super) const RECHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(30);

impl WsHub {
    /// Has every open socket check its credential now.
    ///
    /// Called after anything that takes access away. Names nobody, because each socket knows which
    /// token opened it and one indexed read apiece is cheaper than getting the audience wrong.
    pub fn recheck_credentials(&self) {
        self.credential_changes.send_replace(());
    }
}

/// Returns once `token_hash` no longer signs anyone in.
///
/// Only a definite answer ends the wait. A lookup that fails says nothing about the token, and
/// closing on it would turn one database hiccup into every client reconnecting at once.
pub(super) async fn until_revoked(
    hub: &WsHub,
    db: &Db,
    token_hash: &str,
    every: std::time::Duration,
) {
    let mut changes = hub.credential_changes.subscribe();
    let mut ticker = tokio::time::interval(every);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        // The first tick is immediate, which covers a change made between the token being accepted
        // and this subscription.
        tokio::select! {
            _ = ticker.tick() => {}
            Ok(()) = changes.changed() => {}
        }
        match db.token_is_live(token_hash) {
            Ok(true) => {}
            Ok(false) => return,
            Err(e) => tracing::warn!("could not recheck a socket's credential: {e}"),
        }
    }
}
