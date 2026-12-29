//! Handing a sign-in over to Wanda, which waits outside the browser.
//!
//! The address that opens Wanda can be seen by any app that claims the same one, so it carries no
//! token. It carries a code, and trading that takes the verifier whose hash Wanda sent when it
//! opened the browser (RFC 7636). Another app that catches the code has nothing to trade it with.

use super::arrival::Arrival;
use super::*;
use crate::credentials::secure_eq;
use crate::oidc::{base64url, random_token};
use axum::extract::{ConnectInfo, State};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Where Wanda is opened. Fixed, so nobody can have a sign-in sent anywhere else.
const WANDA: &str = "wanda://agro";

/// A SHA-256 in base64url without padding.
const CHALLENGE_LEN: usize = 43;
const MAX_STATE_LEN: usize = 128;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct WandaQuery {
    /// The SHA-256 of a verifier Wanda keeps, in base64url without padding.
    #[serde(default)]
    challenge: String,
    /// Handed back as it came, for Wanda to recognise its own request by.
    #[serde(default)]
    state: String,
    /// What to call this phone in the lists.
    pub(super) device: Option<String>,
    /// The language Wanda is in, such as `fr`, for the page where people sign in.
    pub(super) lang: Option<String>,
}

/// What Wanda asked for, once it looks right.
#[derive(Clone)]
pub(super) struct Asked {
    challenge: String,
    state: String,
}

impl WandaQuery {
    pub(super) fn asked(&self) -> Result<Asked, Refused> {
        let is_base64url = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
        let right = self.challenge.len() == CHALLENGE_LEN
            && self.challenge.chars().all(is_base64url)
            && (1..=MAX_STATE_LEN).contains(&self.state.len())
            && self.state.chars().all(is_base64url);
        match right {
            true => Ok(Asked {
                challenge: self.challenge.clone(),
                state: self.state.clone(),
            }),
            false => Err(Refused::StartAgain),
        }
    }
}

/// A sign-in its owner has said yes to, waiting for Wanda to come for it.
pub(super) struct HandOver {
    challenge: String,
    pub(super) arrival: Arrival,
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct AnswerBody {
    allow: bool,
}

/// `POST /api/v1/kolbxyz/wanda/answer` — what the person said about connecting Wanda.
#[utoipa::path(
    post,
    path = "/api/v1/kolbxyz/wanda/answer",
    tag = "kolbxyz",
    request_body = AnswerBody,
    responses(
        (status = 200, description = "`{ to }`, the address that opens Wanda"),
        (status = 400, description = "`start_again`", body = crate::openapi::ApiError),
        (status = 403, description = "`not_active`", body = crate::openapi::ApiError),
    ),
)]
pub async fn wanda_answer(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<AnswerBody>,
) -> Result<Json<Value>, Refused> {
    let kolbxyz = enter(&state, peer, &headers)?;
    if body.allow {
        let subject = arrival::look(kolbxyz, &headers, |a| a.finished.user.id.clone())?;
        arrival::account_of(&state, subject)?;
    }
    let mut arrival = arrival::take(kolbxyz, &headers, |arrival| arrival.wanda.is_some())?;
    let asked = arrival.wanda.take().ok_or(Refused::StartAgain)?;
    let answer = if body.allow {
        let code = random_token();
        let hand_over = HandOver {
            challenge: asked.challenge,
            arrival,
        };
        kolbxyz.hand_overs.put(&code, hand_over);
        format!("code={code}")
    } else {
        kolbxyz.let_go(&arrival.finished.token).await;
        "error=cancelled".to_string()
    };
    let to = format!("{WANDA}?{answer}&state={}", asked.state);
    Ok(Json(json!({ "to": to })))
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct TokenBody {
    code: String,
    verifier: String,
}

/// `POST /api/v1/kolbxyz/wanda/token` — Wanda trades its code for a device token.
#[utoipa::path(
    post,
    path = "/api/v1/kolbxyz/wanda/token",
    tag = "kolbxyz",
    request_body = TokenBody,
    responses(
        (status = 200, description = "Signed in", body = crate::openapi::LoginResponse),
        (status = 400, description = "`start_again`: used, too old, or not this verifier's", body = crate::openapi::ApiError),
        (status = 403, description = "`not_active`", body = crate::openapi::ApiError),
    ),
)]
pub async fn wanda_token(
    State(state): State<AppState>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<TokenBody>,
) -> Result<Response, Refused> {
    let kolbxyz = enter(&state, peer, &headers)?;
    let HandOver { challenge, arrival } = kolbxyz
        .hand_overs
        .take(&body.code)
        .ok_or(Refused::StartAgain)?;
    let presented = base64url(&Sha256::digest(&body.verifier));
    let account = if secure_eq(&presented, &challenge) {
        arrival::account_of(&state, arrival.finished.user.id.clone())
    } else {
        Err(Refused::StartAgain)
    };
    match account {
        Ok(account) => {
            let address = crate::login::client_ip(peer, &headers);
            arrival::let_in(&state, kolbxyz, &account, arrival, &address).await
        }
        Err(refused) => {
            kolbxyz.let_go(&arrival.finished.token).await;
            Err(refused)
        }
    }
}
