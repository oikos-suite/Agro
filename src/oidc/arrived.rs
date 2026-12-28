//! Giving a finished sign-in to the page of the browser it was finished in.
//!
//! The address that browser lands on carries nothing. Anyone can write an address, so a page that
//! took a session from one could not tell whose it is. The sign-in waits here instead, under a
//! cookie no script can read, until the page asks for it.

use super::browser::{mark_of, marking_cookie};
use super::finish::turned_away;
use super::*;
use crate::AppState;
use axum::extract::State;
use axum::http::{header, HeaderMap};
use axum::Json;
use serde_json::{json, Value};

/// Keeps the sign-in for this browser, and sends it to the page that will ask for it.
pub(super) fn wait(state: &AppState, config: &Config, username: String) -> Response {
    // A mark of its own: the one the flow left has been used.
    let mark = random_token();
    let cookie = marking_cookie(config, &mark);
    let arrived = &state.oidc_flows.arrived;
    // Whoever never asked is forgotten: they hold nothing yet that would have to be ended.
    drop(arrived.take_abandoned());
    arrived.put(&mark, username);
    ([(header::SET_COOKIE, cookie)], Redirect::to("/#sso")).into_response()
}

/// `POST /api/v1/oidc/session` — the session of whoever has just signed in in this browser. Once.
///
/// Takes a JSON body, empty as it is, so that no page of another site can send it.
#[utoipa::path(
    post,
    path = "/api/v1/oidc/session",
    tag = "oidc",
    responses(
        (status = 200, description = "Signed in", body = crate::openapi::LoginResponse),
        (status = 400, description = "Nobody has just signed in in this browser, or they may not",
         body = crate::openapi::ApiError),
        (status = 404, description = "SSO is not configured on this server"),
    ),
)]
pub async fn session(
    State(state): State<AppState>,
    headers: HeaderMap,
    _body: Json<Value>,
) -> Response {
    match Config::from_env() {
        Some(config) => collect(&state, &config, &headers),
        None => not_configured(),
    }
}

pub(super) fn collect(state: &AppState, config: &Config, headers: &HeaderMap) -> Response {
    open(state, config, headers).unwrap_or_else(|why| {
        (StatusCode::BAD_REQUEST, Json(json!({ "error": why }))).into_response()
    })
}

fn open(state: &AppState, config: &Config, headers: &HeaderMap) -> Result<Response, &'static str> {
    let username = mark_of(config, headers)
        .and_then(|mark| state.oidc_flows.arrived.take(mark))
        .ok_or("that sign-in took too long or was already used — please try again")?;
    let account = state
        .db
        .account(&username)
        .map_err(|err| {
            tracing::error!("could not look up whoever signed in through SSO: {err}");
            "something went wrong on this server — please try again"
        })?
        .ok_or("that account is not here any more")?;
    if let Some(why) = turned_away(state, &account) {
        return Err(why);
    }
    let token = state
        .db
        .mint_device_token(&account.username, "browser via SSO")
        .map_err(|err| {
            tracing::error!("could not open a session: {err}");
            "could not issue a token"
        })?;
    state.db.record_event(
        crate::audit::Event::LoginSucceeded,
        crate::audit::Record::new()
            .user(&account.username)
            .detail("via SSO"),
    );
    // The vault envelope rides along exactly as it does for a passphrase login, still sealed.
    Ok(crate::login::signed_in(state, &account, &token))
}
