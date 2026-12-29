//! Leaving for the kolbxyz account.

use super::browser::marking_cookie;
use super::*;
use crate::auth::AuthedUser;
use crate::oidc::{base64url, random_token};
use axum::extract::{ConnectInfo, Query, State};
use axum::http::header;
use axum::response::Redirect;
use axum::Extension;
use serde::Deserialize;
use sha2::{Digest, Sha256};

/// What a browser left for. Decided here before it leaves, never by what it comes back with.
#[derive(Clone)]
pub(super) enum Errand {
    /// The dashboard, in this browser.
    SignIn,
    /// Wanda, which opened this browser.
    Wanda(wanda::Asked),
    /// Proof that the owner of this device is here, for something grave.
    Confirm {
        username: String,
        token_hash: String,
    },
    /// Linking an account that has no passphrase to do it with, from a device that is signed in.
    Link { username: String },
}

pub(super) struct Flow {
    pub(super) verifier: String,
    /// The mark left in the browser it started in.
    pub(super) browser: String,
    pub(super) errand: Errand,
    pub(super) device: String,
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct StartQuery {
    /// What to call this device in the lists, such as `Firefox on Linux`.
    device: Option<String>,
    /// The language the dashboard is in, such as `fr`, for the page where people sign in.
    lang: Option<String>,
}

/// `GET /api/v1/kolbxyz/start` — sends the browser to the kolbxyz account to sign in.
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/start",
    tag = "kolbxyz",
    params(StartQuery),
    responses((status = 303, description = "To the kolbxyz account, or to the dashboard with \
                                             `#kolbxyzError=` and a reason")),
)]
pub async fn start(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<StartQuery>,
) -> Response {
    match enter(&state, peer, &headers) {
        Ok(kolbxyz) => leave(
            kolbxyz,
            Errand::SignIn,
            device_name(query.device, "Browser"),
            query.lang,
        ),
        Err(refused) => refused.to_page(),
    }
}

/// `GET /api/v1/kolbxyz/wanda` — the same, for Wanda, which opens this address in a browser.
///
/// The token never comes back through that browser: see [`wanda`].
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/wanda",
    tag = "kolbxyz",
    params(wanda::WandaQuery),
    responses((status = 303, description = "To the kolbxyz account, or to the dashboard with \
                                             `#kolbxyzError=` and a reason")),
)]
pub async fn start_wanda(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Query(query): Query<wanda::WandaQuery>,
) -> Response {
    let entered = enter(&state, peer, &headers).and_then(|kolbxyz| Ok((kolbxyz, query.asked()?)));
    match entered {
        Ok((kolbxyz, asked)) => leave(
            kolbxyz,
            Errand::Wanda(asked),
            device_name(query.device, "Wanda"),
            query.lang,
        ),
        Err(refused) => refused.to_page(),
    }
}

/// `GET /api/v1/kolbxyz/confirm` — asks for the passkey now, before something grave.
///
/// What it proves is kept with the device that asked, for five minutes.
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/confirm",
    tag = "kolbxyz",
    security(("bearer_token" = [])),
    responses((status = 303, description = "To the kolbxyz account, then to the dashboard with \
                                             `#confirmed`")),
)]
pub async fn confirm(
    State(state): State<AppState>,
    Extension(user): Extension<AuthedUser>,
) -> Response {
    match delegated(&state) {
        Ok(kolbxyz) => leave(
            kolbxyz,
            Errand::Confirm {
                username: user.username().to_string(),
                token_hash: user.token_hash,
            },
            user.device_label,
            None,
        ),
        Err(refused) => refused.to_page(),
    }
}

/// `GET /api/v1/kolbxyz/link` — links the signed-in account, when it has no passphrase.
///
/// One that has a passphrase is linked with it, through `POST` on the same address: a device alone
/// is not proof enough to give an account away.
#[utoipa::path(
    get,
    path = "/api/v1/kolbxyz/link",
    tag = "kolbxyz",
    security(("bearer_token" = [])),
    responses((status = 303, description = "To the kolbxyz account, then to the dashboard with \
                                             `#linked`")),
)]
pub async fn start_link(
    State(state): State<AppState>,
    Extension(user): Extension<AuthedUser>,
) -> Response {
    let username = user.username().to_string();
    let started =
        delegated(&state).and_then(|kolbxyz| match state.db.has_usable_passphrase(&username)? {
            true => Err(Refused::NotProved),
            false => Ok(leave(
                kolbxyz,
                Errand::Link { username },
                user.device_label,
                None,
            )),
        });
    started.unwrap_or_else(Refused::to_page)
}

/// `lang` is for somebody the account does not know yet: it speaks its own language to the others.
fn leave(kolbxyz: &Kolbxyz, errand: Errand, device: String, lang: Option<String>) -> Response {
    let state = random_token();
    let verifier = random_token();
    let browser = random_token();
    let config = &kolbxyz.config;
    // The passkey itself, now, for whatever counts on it. What comes back is checked all the same.
    let fresh = match errand {
        Errand::Confirm { .. } | Errand::Link { .. } => "&fresh=1",
        Errand::SignIn | Errand::Wanda(_) => "",
    };
    let lang = lang
        .filter(|it| it.len() == 2 && it.bytes().all(|b| b.is_ascii_lowercase()))
        .map(|it| format!("&lang={it}"))
        .unwrap_or_default();
    let address = format!(
        "{}/connect?app={}&challenge={}&redirect={}&state={state}{fresh}{lang}",
        config.account,
        urlencoding::encode(&config.app),
        base64url(&Sha256::digest(&verifier)),
        urlencoding::encode(&config.return_address()),
    );
    let cookie = marking_cookie(config, &browser);
    let flow = Flow {
        verifier,
        browser,
        errand,
        device,
    };
    kolbxyz.flows.put(&state, flow);
    ([(header::SET_COOKIE, cookie)], Redirect::to(&address)).into_response()
}

/// A name fit for two device lists, one of which only takes a single line of forty characters.
fn device_name(given: Option<String>, otherwise: &str) -> String {
    let given = given.unwrap_or_default();
    let clean: String = given
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .chars()
        .take(40)
        .collect();
    if clean.is_empty() {
        otherwise.to_string()
    } else {
        clean
    }
}
