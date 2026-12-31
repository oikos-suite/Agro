//! Keeping up with what happens at the kolbxyz account.
//!
//! Every half minute this server asks what changed, then asks about each person and each sign-in
//! concerned. One rule holds throughout: only an answer about somebody changes anything for them.
//! The first thing that goes wrong ends the round, and the next one starts where it stopped.

use super::account::No;
use super::*;
use crate::audit::{Event, Record};
use crate::db::kolbxyz::{Session, Standing};

const EVERY: Duration = Duration::from_secs(30);
/// How many of each to ask about in one round, so that a server with many people spreads the work.
const A_ROUND: usize = 50;
const DAY: i64 = 24 * 3600;
/// How long the things of someone who deleted their kolbxyz account are kept, in case they were
/// mistaken: the passphrase of the account here still gives it back to them.
const KEPT: i64 = 30 * DAY;

/// Watches for as long as the server runs, where signing in is handed over.
pub fn spawn(state: &AppState) {
    let Some(kolbxyz) = state.kolbxyz.clone() else {
        return;
    };
    let state = state.clone();
    tokio::spawn(async move {
        let mut ticker = tokio::time::interval(EVERY);
        let mut trouble: Option<No> = None;
        loop {
            ticker.tick().await;
            // Said when it starts and when it ends, not every half minute in between.
            match (tick(&state, &kolbxyz).await, &trouble) {
                (Ok(()), None) => {}
                (Ok(()), Some(_)) => {
                    tracing::info!("the kolbxyz account answers again");
                    trouble = None;
                }
                (Err(no), Some(before)) if no == *before => {}
                (Err(no), _) => {
                    match &no {
                        No::Setup(why) => {
                            tracing::error!("the kolbxyz account refuses this server: {why}")
                        }
                        other => tracing::warn!("cannot follow the kolbxyz account: {other:?}"),
                    }
                    trouble = Some(no);
                }
            }
        }
    });
}

impl From<rusqlite::Error> for No {
    fn from(error: rusqlite::Error) -> Self {
        No::Away(format!("this server's own database: {error}"))
    }
}

pub(super) async fn tick(state: &AppState, kolbxyz: &Kolbxyz) -> Result<(), No> {
    hear(state, kolbxyz).await?;
    let mut anyone = ask_about_people(state, kolbxyz).await?;
    anyone |= ask_about_sign_ins(state, kolbxyz).await?;
    anyone |= erase(state)?;
    if anyone {
        state.ws_hub.recheck_credentials();
    }
    tidy(state, kolbxyz).await?;
    friends::hand_over_what_waits(state, kolbxyz, A_ROUND).await
}

/// Reads what changed since the last time and marks whom to ask about.
async fn hear(state: &AppState, kolbxyz: &Kolbxyz) -> Result<(), No> {
    let cursor = state.db.kolbxyz_cursor()?;
    let heard = kolbxyz.account.changes(cursor.as_deref()).await?;

    let first_heard = state.db.kolbxyz_first_heard()?;
    let link_by = kolbxyz
        .config
        .link_days
        .map(|days| first_heard + days * DAY);
    if state.db.kolbxyz_link_by()? != link_by {
        state.db.set_kolbxyz_link_by(link_by)?;
    }

    // From the first time the account keeps friends, what it says of each person counts.
    let began = heard.friends != state.db.kolbxyz_keeps_friends()?;
    if began {
        state.db.set_kolbxyz_keeps_friends(heard.friends)?;
    }

    let next = heard.next.to_string();
    if cursor.is_none() || heard.everyone || began {
        state.db.kolbxyz_ask_about_everyone(&next)?;
    } else if cursor.as_deref() != Some(&next) {
        let people: Vec<String> = heard.changes.into_iter().map(|c| c.user).collect();
        state.db.kolbxyz_changed(&people, &next)?;
    }
    Ok(())
}

/// Says whether anybody's access changed.
async fn ask_about_people(state: &AppState, kolbxyz: &Kolbxyz) -> Result<bool, No> {
    let now = chrono::Utc::now().timestamp();
    let mut anyone = false;
    for subject in state.db.kolbxyz_people_to_ask(now, A_ROUND)? {
        let standing = match kolbxyz.account.person(&subject).await {
            Ok((person, theirs)) => {
                state.db.refresh_kolbxyz_person(&person)?;
                if let Some(theirs) = theirs {
                    let news = state.db.apply_kolbxyz_friends(&subject, &theirs)?;
                    friends::tell(&state.ws_hub, &news, None);
                }
                Standing::Active
            }
            Err(No::Suspended { until }) => Standing::Suspended { until },
            Err(No::Deleted) => Standing::Deleted,
            Err(No::Unknown) => Standing::Unknown,
            Err(no) => return Err(no),
        };
        if state.db.set_kolbxyz_standing(&subject, standing)? {
            anyone = true;
            if let Some(account) = state.db.account_for_kolbxyz(&subject)? {
                state.db.record_event(
                    Event::AccountStateChanged,
                    Record::new()
                        .user(&account.username)
                        .detail(format!("kolbxyz says {}", standing.as_str())),
                );
            }
        }
    }
    Ok(anyone)
}

async fn ask_about_sign_ins(state: &AppState, kolbxyz: &Kolbxyz) -> Result<bool, No> {
    let now = chrono::Utc::now().timestamp();
    let mut anyone = false;
    for session in state.db.kolbxyz_sessions_to_ask(now, A_ROUND)? {
        let stands = match open(kolbxyz, &session) {
            Some(token) => kolbxyz.account.sign_in_stands(&token).await,
            // Nothing can be asked about it. That says nothing about the person either.
            None => Ok(()),
        };
        match stands {
            // What becomes of the person is asked separately, and reaches every device of theirs.
            Ok(()) | Err(No::Suspended { .. } | No::Deleted | No::Unknown) => {
                state.db.kolbxyz_session_stands(&session.id)?;
            }
            Err(No::SignedOut) => {
                state.db.end_kolbxyz_session(&session.id)?;
                anyone = true;
            }
            Err(no) => return Err(no),
        }
    }
    Ok(anyone)
}

/// Erases the accounts of people who deleted theirs a month ago.
fn erase(state: &AppState) -> Result<bool, No> {
    let now = chrono::Utc::now().timestamp();
    let mut anyone = false;
    for username in state.db.kolbxyz_deleted_before(now - KEPT)? {
        // An administrator's is left for them to deal with: the server is theirs.
        if state.db.account(&username)?.is_none_or(|a| a.is_admin()) {
            continue;
        }
        if state.db.delete_user(&username)? {
            anyone = true;
            state.db.record_event(
                Event::AccountDeleted,
                Record::new().detail("a month after its owner deleted their kolbxyz account"),
            );
        }
    }
    Ok(anyone)
}

/// Ends, over there, the sign-ins nothing here depends on any more.
async fn tidy(state: &AppState, kolbxyz: &Kolbxyz) -> Result<(), No> {
    for session in state.db.unused_kolbxyz_sessions()? {
        if let Some(token) = open(kolbxyz, &session) {
            kolbxyz.account.sign_out(&token).await?;
        }
        state.db.end_kolbxyz_session(&session.id)?;
    }
    kolbxyz.flows.take_abandoned();
    let handed = kolbxyz.hand_overs.take_abandoned();
    let arrivals = kolbxyz.arrivals.take_abandoned();
    for arrival in arrivals
        .into_iter()
        .chain(handed.into_iter().map(|h| h.arrival))
    {
        kolbxyz.let_go(&arrival.finished.token).await;
    }
    Ok(())
}

fn open(kolbxyz: &Kolbxyz, session: &Session) -> Option<String> {
    kolbxyz
        .config
        .sealer
        .unseal(&session.token_sealed)
        .inspect_err(|why| tracing::error!("cannot ask about a kolbxyz sign-in: {why}"))
        .ok()
}
