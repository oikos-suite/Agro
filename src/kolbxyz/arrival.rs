//! Someone the kolbxyz account vouches for, and what is still to be asked of them.
//!
//! They are known here by the cookie in their browser and nothing else. The page asks where things
//! stand, asks the person, and ends with a device token like any other.

use super::account::Finished;
use super::browser::mark_of;
use super::*;
use crate::audit::{Event, Record};
use crate::db::identity::{Account, AccountState};
use crate::db::kolbxyz::Person;
use axum::extract::{ConnectInfo, State};
use serde_json::Value;

pub(super) struct Arrival {
    pub(super) finished: Finished,
    pub(super) device: String,
    /// Set when it is Wanda that is waiting, rather than this browser.
    pub(super) wanda: Option<wanda::Asked>,
}

/// Looks at whoever arrived in this browser, and leaves them there.
pub(super) fn look<R>(
    kolbxyz: &Kolbxyz,
    headers: &HeaderMap,
    with: impl FnOnce(&Arrival) -> R,
) -> Result<R, Refused> {
    mark_of(&kolbxyz.config, headers)
        .and_then(|mark| kolbxyz.arrivals.look(mark, with))
        .ok_or(Refused::StartAgain)
}

/// Takes whoever arrived in this browser, if they came for what `wanted` says.
pub(super) fn take(
    kolbxyz: &Kolbxyz,
    headers: &HeaderMap,
    wanted: impl FnOnce(&Arrival) -> bool,
) -> Result<Arrival, Refused> {
    let mark = mark_of(&kolbxyz.config, headers).ok_or(Refused::StartAgain)?;
    match kolbxyz.arrivals.look(mark, wanted) {
        Some(true) => kolbxyz.arrivals.take(mark).ok_or(Refused::StartAgain),
        Some(false) | None => Err(Refused::StartAgain),
    }
}

/// `GET /api/v1/kolbxyz/arrival` — what to ask whoever has just come back.
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/arrival",
    tag = "kolbxyz",
    responses(
        (status = 200, description = "`step` is `first-time` (did they use this server \
                                       before? `canLink`, `signupsOpen`), \
                                       `connect-wanda` (say yes or no), `ready` (ask for the \
                                       session) or `blocked` (`reason`: `pending`, `suspended`). \
                                       With the kolbxyz `name` and `picture`"),
        (status = 400, description = "Nobody has arrived in this browser", body = crate::openapi::ApiError),
    ),
)]
pub async fn arrival(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Result<Json<Value>, Refused> {
    let kolbxyz = enter(&state, peer, &headers)?;
    next(&state, kolbxyz, &headers)
}

/// The next thing to ask. Also the answer to every step that moves on from the one before.
pub(super) fn next(
    state: &AppState,
    kolbxyz: &Kolbxyz,
    headers: &HeaderMap,
) -> Result<Json<Value>, Refused> {
    look(kolbxyz, headers, |arrival| {
        let person = &arrival.finished.user;
        let mut step = match state.db.account_for_kolbxyz(&person.id)? {
            None => json!({
                "step": "first-time",
                "canLink": !arrival.finished.sign_in.recovered,
                "signupsOpen": kolbxyz.config.newcomers.is_some(),
            }),
            Some(account) if !account.state.is_active() => json!({
                "step": "blocked",
                "reason": account.state.as_str(),
            }),
            Some(account) => json!({
                "step": if arrival.wanda.is_some() { "connect-wanda" } else { "ready" },
                "account": account.username,
                "device": arrival.device,
            }),
        };
        step["name"] = json!(person.username);
        step["picture"] = json!(person.picture);
        Ok(Json(step))
    })?
}

/// `POST /api/v1/kolbxyz/create` — whoever arrived has nothing here to bring over.
///
/// Only ever asked while somebody could have: see [`make_room`] for when nobody can.
#[utoipa::path(
    post,
    path = "/api/v1/kolbxyz/create",
    tag = "kolbxyz",
    responses(
        (status = 200, description = "The next step, as `GET /api/v1/kolbxyz/arrival` gives it"),
        (status = 400, description = "`start_again`", body = crate::openapi::ApiError),
        (status = 403, description = "`closed`: this server takes nobody new", body = crate::openapi::ApiError),
        (status = 409, description = "`already_linked`", body = crate::openapi::ApiError),
    ),
)]
pub async fn create(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    _body: Json<Value>,
) -> Result<Json<Value>, Refused> {
    let kolbxyz = enter(&state, peer, &headers)?;
    let person = look(kolbxyz, &headers, |arrival| arrival.finished.user.clone())?;
    make_room(&state, kolbxyz, &person, peer, &headers)?;
    next(&state, kolbxyz, &headers)
}

/// Takes in somebody new, if this server does.
///
/// It is not an account they make: theirs is the kolbxyz one, and this is where Agro keeps what is
/// theirs. So it asks for nothing, and mostly happens on the way back from there.
pub(super) fn make_room(
    state: &AppState,
    kolbxyz: &Kolbxyz,
    person: &Person,
    peer: SocketAddr,
    headers: &HeaderMap,
) -> Result<(), Refused> {
    let newcomers = kolbxyz.config.newcomers.ok_or(Refused::Closed)?;
    // A server with no account at all is waiting for its administrator, who has a setup token.
    if state.db.user_count()? == 0 {
        return Err(Refused::Closed);
    }
    let account = state.db.create_kolbxyz_account(newcomers, person)?;
    state.db.record_event(
        Event::AccountCreated,
        Record::new()
            .user(&account.username)
            .ip(&crate::login::client_ip(peer, headers))
            .detail(format!("via kolbxyz, state {}", account.state.as_str())),
    );
    Ok(())
}

/// `POST /api/v1/kolbxyz/session` — ends the sign-in, with a token for this browser.
///
/// Takes a JSON body, empty as it is, so that no page of another site can send it.
#[utoipa::path(
    post,
    path = "/api/v1/kolbxyz/session",
    tag = "kolbxyz",
    responses(
        (status = 200, description = "Signed in", body = crate::openapi::LoginResponse),
        (status = 400, description = "`start_again`", body = crate::openapi::ApiError),
        (status = 403, description = "`not_active`", body = crate::openapi::ApiError),
    ),
)]
pub async fn session(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    _body: Json<Value>,
) -> Result<Response, Refused> {
    let kolbxyz = enter(&state, peer, &headers)?;
    let account = account_of(
        &state,
        look(kolbxyz, &headers, |a| a.finished.user.id.clone())?,
    )?;
    let arrival = take(kolbxyz, &headers, |arrival| arrival.wanda.is_none())?;
    let address = crate::login::client_ip(peer, &headers);
    let_in(&state, kolbxyz, &account, arrival, &address).await
}

/// The account of a person, when it is one that can be used.
pub(super) fn account_of(state: &AppState, subject: String) -> Result<Account, Refused> {
    let account = state
        .db
        .account_for_kolbxyz(&subject)?
        .ok_or(Refused::StartAgain)?;
    match account.state {
        AccountState::Active => Ok(account),
        _ => Err(Refused::NotActive),
    }
}

/// Mints the token of the device they came from, and ends the arrival either way.
pub(super) async fn let_in(
    state: &AppState,
    kolbxyz: &Kolbxyz,
    account: &Account,
    arrival: Arrival,
    address: &str,
) -> Result<Response, Refused> {
    let Finished { sign_in, token, .. } = &arrival.finished;
    let minted = kolbxyz.config.sealer.seal(token).and_then(|sealed| {
        state
            .db
            .open_kolbxyz_session(
                &account.username,
                &arrival.device,
                &sealed,
                sign_in.proved_until(),
            )
            .map_err(|error| error.to_string())
    });
    match minted {
        Ok(minted) => {
            state.db.record_event(
                Event::LoginSucceeded,
                Record::new()
                    .user(&account.username)
                    .ip(address)
                    .device(&arrival.device)
                    .detail("via kolbxyz"),
            );
            Ok(crate::login::signed_in(state, account, &minted))
        }
        Err(error) => {
            tracing::error!("could not open a session: {error}");
            kolbxyz.let_go(token).await;
            Err(Refused::Broken)
        }
    }
}
