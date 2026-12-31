//! Coming back from the kolbxyz account.

use super::account::{Finished, No};
use super::arrival::Arrival;
use super::browser::{carries, marking_cookie};
use super::start::Errand;
use super::*;
use crate::db::kolbxyz::Person;
use crate::oidc::random_token;
use axum::extract::{ConnectInfo, Query, State};
use axum::http::header;
use axum::response::Redirect;
use serde::Deserialize;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct CallbackQuery {
    kolbxyz_code: Option<String>,
    kolbxyz_state: Option<String>,
    kolbxyz_error: Option<String>,
}

/// `GET /api/v1/kolbxyz/callback` — where the kolbxyz account sends the browser back.
///
/// Ends on the dashboard with `#kolbxyz`, which carries nothing: whoever arrived is known by the
/// cookie. See [`arrival`].
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/callback",
    tag = "kolbxyz",
    params(CallbackQuery),
    responses((status = 303, description = "To the dashboard, with `#kolbxyz`, `#confirmed`, \
                                             `#linked`, or `#kolbxyzError=` and a reason")),
)]
pub async fn callback(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Response {
    match come_back(&state, peer, &headers, query).await {
        Ok(response) => response,
        Err(refused) => refused.to_page(),
    }
}

async fn come_back(
    state: &AppState,
    peer: SocketAddr,
    headers: &HeaderMap,
    query: CallbackQuery,
) -> Result<Response, Refused> {
    let kolbxyz = enter(state, peer, headers)?;
    let flow = query
        .kolbxyz_state
        .and_then(|state| kolbxyz.flows.take(&state))
        .filter(|flow| carries(&kolbxyz.config, headers, &flow.browser))
        .ok_or(Refused::StartAgain)?;
    if query.kolbxyz_error.is_some() {
        return Err(Refused::Cancelled);
    }
    let code = query.kolbxyz_code.ok_or(Refused::StartAgain)?;
    let finished = kolbxyz
        .account
        .finish(&code, &flow.verifier, &flow.device)
        .await
        .map_err(|no| match no {
            No::Suspended { .. } => Refused::Suspended,
            No::SignedOut | No::Deleted | No::Unknown | No::StartAgain => Refused::StartAgain,
            No::Setup(why) => {
                tracing::error!("the kolbxyz account refuses this server: {why}");
                Refused::Away
            }
            No::Refused { code, .. } => {
                tracing::error!("the kolbxyz account refused a sign-in: {code}");
                Refused::Away
            }
            No::Away(why) => {
                tracing::warn!("the kolbxyz account could not finish a sign-in: {why}");
                Refused::Away
            }
        })?;

    match flow.errand {
        Errand::SignIn | Errand::Wanda(_) => {
            if let Err(refused) = greet(state, kolbxyz, &finished.user, peer, headers) {
                kolbxyz.let_go(&finished.token).await;
                return Err(refused);
            }
            let wanda = match flow.errand {
                Errand::Wanda(asked) => Some(asked),
                _ => None,
            };
            Ok(wait(kolbxyz, finished, flow.device, wanda))
        }
        Errand::Confirm {
            username,
            token_hash,
        } => {
            // It was only ever for this one answer.
            kolbxyz.let_go(&finished.token).await;
            prove(state, &username, &token_hash, &finished)?;
            Ok(Redirect::to("/#confirmed").into_response())
        }
        Errand::Link { username } => {
            kolbxyz.let_go(&finished.token).await;
            finished.sign_in.proved_until().ok_or(Refused::NotProved)?;
            link::tie(state, &username, &finished.user, None)?;
            Ok(Redirect::to("/#linked").into_response())
        }
    }
}

/// Notes that a person is back, and makes room for them if they are new and nothing here could be
/// theirs. Otherwise only they can tell, and the page asks.
fn greet(
    state: &AppState,
    kolbxyz: &Kolbxyz,
    person: &Person,
    peer: SocketAddr,
    headers: &HeaderMap,
) -> Result<(), Refused> {
    state.db.kolbxyz_arrived(person)?;
    if state.db.account_for_kolbxyz(&person.id)?.is_some() || state.db.has_unclaimed_accounts()? {
        return Ok(());
    }
    match arrival::make_room(state, kolbxyz, person, peer, headers) {
        // They came in twice at once, and the other one was first.
        Err(Refused::AlreadyLinked) => Ok(()),
        done => done,
    }
}

/// Keeps whoever arrived on this server while the page asks them what is left to ask.
fn wait(
    kolbxyz: &Kolbxyz,
    finished: Finished,
    device: String,
    wanda: Option<wanda::Asked>,
) -> Response {
    // A mark of its own: the one the flow left has been used.
    let mark = random_token();
    let cookie = marking_cookie(&kolbxyz.config, &mark);
    kolbxyz.arrivals.put(
        &mark,
        Arrival {
            finished,
            device,
            wanda,
        },
    );
    ([(header::SET_COOKIE, cookie)], Redirect::to("/#kolbxyz")).into_response()
}

fn prove(
    state: &AppState,
    username: &str,
    token_hash: &str,
    finished: &Finished,
) -> Result<(), Refused> {
    let link = state.db.kolbxyz_link(username)?;
    if link.is_none_or(|link| link.subject != finished.user.id) {
        return Err(Refused::OtherPerson);
    }
    let until = finished.sign_in.proved_until().ok_or(Refused::NotProved)?;
    match state.db.kolbxyz_proved(username, token_hash, until)? {
        true => Ok(()),
        // Signed out while they were away.
        false => Err(Refused::StartAgain),
    }
}
