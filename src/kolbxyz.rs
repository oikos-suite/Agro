//! Signing in with a kolbxyz account, on a server whose operator hands that job over.
//!
//! Off unless [`Config::from_env`] finds all it needs, and then nothing here runs and nothing is
//! ever sent anywhere: a self-hosted Agro keeps its own accounts. On, kolbxyz says *who someone
//! is*, and Agro goes on deciding what they may do here: their role, their limits, whether the
//! administrator has suspended them. An administrator over there is nobody in particular here.
//!
//! # How a sign-in goes
//!
//! 1. The browser leaves for the kolbxyz account ([`start`]) and comes back with a one-use code.
//! 2. This server trades it, with its own key, for the person and a token ([`account`]). Neither
//!    ever reaches the page.
//! 3. The person waits on this server as an [`arrival::Arrival`], tied to that one browser by a
//!    cookie, while the page asks what is left to ask ([`arrival`]).
//! 4. The page gets an ordinary device token. Or Wanda does, through a second one-use code that
//!    only the copy of Wanda that asked can trade ([`wanda`]).
//!
//! # What shapes it
//!
//! > **There is one account, and it is the kolbxyz one.** What Agro keeps under a username of its
//! > own is that person's things: their library, their devices, their backups. Nobody is asked to
//! > make, name or look after anything here. Friends and the language are the account's too: the
//! > same in every service ([`friends`], [`language`]).
//!
//! > **A person is never matched to anything here by name.** What was here before kolbxyz was is
//! > claimed with its passphrase, once.
//!
//! The answers that matter arrive without being asked for: [`watch`] hears within a minute that
//! someone was suspended, signed out or deleted. And only an answer *about a person* takes anything
//! away. A kolbxyz account that is down, or refuses this server's key, signs nobody out.

use crate::pending::Pending;
use crate::rate_limit::FixedWindow;
use crate::AppState;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;
use std::net::SocketAddr;
use std::time::Duration;

mod account;
mod arrival;
mod browser;
mod callback;
mod config;
mod friends;
mod language;
mod link;
mod refused;
mod start;
mod wanda;
mod watch;

#[cfg(test)]
mod tests;

pub use arrival::{__path_arrival, __path_create, __path_session, arrival, create, session};
pub use callback::{__path_callback, callback};
pub use config::{__path_config, config, Config};
pub use friends::{at_the_account, Act};
pub use language::choose_language;
pub use link::{__path_link, link, LinkBody};
pub use refused::Refused;
pub use start::{
    __path_confirm, __path_start, __path_start_link, __path_start_wanda, confirm, start,
    start_link, start_wanda,
};
pub use wanda::{
    __path_wanda_answer, __path_wanda_token, wanda_answer, wanda_token, AnswerBody, TokenBody,
};
pub use watch::spawn;

/// How long someone may take over at the kolbxyz account, and then over the questions here.
const FLOW_TTL: Duration = Duration::from_secs(600);
/// How long Wanda has to trade its code, once the page has sent it back.
const HAND_OVER_TTL: Duration = Duration::from_secs(60);
/// How long a passkey just used counts for something grave.
const PROVED_SECS: i64 = 300;

/// What one address may do here without being signed in, per five minutes.
const TRIES: usize = 120;
const TRIES_WINDOW: Duration = Duration::from_secs(300);

/// Everything in flight between this server and the kolbxyz account.
///
/// In memory, like the OIDC flows: a restart makes people start again, which is what it should do.
pub struct Kolbxyz {
    config: Config,
    account: account::Account,
    flows: Pending<start::Flow>,
    arrivals: Pending<arrival::Arrival>,
    hand_overs: Pending<wanda::HandOver>,
    tries: FixedWindow,
}

impl Kolbxyz {
    pub fn new(config: Config) -> reqwest::Result<Self> {
        Ok(Self {
            account: account::Account::new(&config)?,
            config,
            flows: Pending::new(FLOW_TTL),
            arrivals: Pending::new(FLOW_TTL),
            hand_overs: Pending::new(HAND_OVER_TTL),
            tries: FixedWindow::new(),
        })
    }

    /// Where people look after their account.
    pub(crate) fn account_address(&self) -> &str {
        &self.config.account
    }

    /// Ends a sign-in over there that nothing here will use.
    ///
    /// Best-effort: one that is missed ends by itself, unused, and opens nothing here meanwhile.
    async fn let_go(&self, token: &str) {
        if let Err(no) = self.account.sign_out(token).await {
            tracing::debug!("a kolbxyz sign-in was left to lapse: {no:?}");
        }
    }
}

/// This server's side of it, or the answer that there is none.
fn delegated(state: &AppState) -> Result<&Kolbxyz, Refused> {
    state.kolbxyz.as_deref().ok_or(Refused::Off)
}

/// The same, for a request from somebody who is not signed in: counted by address.
fn enter<'a>(
    state: &'a AppState,
    peer: SocketAddr,
    headers: &HeaderMap,
) -> Result<&'a Kolbxyz, Refused> {
    let kolbxyz = delegated(state)?;
    let address = crate::login::client_ip(peer, headers);
    match kolbxyz.tries.charge(&address, 1, TRIES, TRIES_WINDOW) {
        true => Ok(kolbxyz),
        false => Err(Refused::TooMany),
    }
}

/// Whether this account signs in with kolbxyz and in no other way.
///
/// Asked by the ways in that came before. They stay open to an account that is not linked yet,
/// because the passphrase is what will link it, and because its devices still depend on them.
pub fn signs_in_with_kolbxyz(state: &AppState, username: &str) -> bool {
    state.kolbxyz.is_some() && !matches!(state.db.kolbxyz_link(username), Ok(None))
}
