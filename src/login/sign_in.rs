//! Passphrase sign-in.

use super::*;
use crate::db::identity::Account;
use crate::AppState;
use axum::{
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use std::net::SocketAddr;

#[derive(Deserialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LoginBody {
    username: String,
    passphrase: String,
    /// What to call this device in the app-password list. Defaults to something honest.
    label: Option<String>,
    /// The second factor, when the account has one. A recovery code is also accepted here.
    ///
    /// Optional because the client does not know whether it is needed until it has asked: the
    /// first attempt comes without it and is answered with `totpRequired`, and the client asks the
    /// user and sends the whole thing again.
    #[serde(default)]
    totp_code: Option<String>,
}

/// Exchanges a passphrase for a device token.
///
/// The passphrase itself is never a bearer token — that equivalence is what let a revocable device
/// credential be traded for the permanent account one. What comes back is scoped to this device
/// and can be revoked on its own.
#[utoipa::path(
    post,
    path = "/api/v1/login",
    tag = "auth",
    request_body = LoginBody,
    responses(
        (status = 200, description = "Signed in", body = crate::openapi::LoginResponse),
        (status = 401, description = "Credentials rejected, or a second factor is required or was \
                                       rejected — disambiguated by the X-Agro-Auth-Stage response \
                                       header and the totpRequired body field, since the status \
                                       code is the same for all three by design (kept for client \
                                       compatibility).", body = crate::openapi::ApiError),
        (status = 429, description = "Too many attempts", body = crate::openapi::ApiError),
    ),
)]
pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(body): Json<LoginBody>,
) -> Response {
    let address = client_ip(addr, &headers);
    let attempt = Attempt {
        username: &body.username,
        passphrase: &body.passphrase,
        totp_code: body.totp_code.as_deref(),
        address: &address,
    };
    let account = match authenticate(&state, attempt, Purpose::SignIn).await {
        Ok(account) => account,
        Err(answer) => return *answer,
    };

    let label = body
        .label
        .as_deref()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .unwrap_or("device");

    match state.db.mint_device_token(&account.username, label) {
        Ok(token) => {
            state.db.record_event(
                crate::audit::Event::LoginSucceeded,
                crate::audit::Record::new()
                    .user(&account.username)
                    .ip(&address)
                    .device(label),
            );
            signed_in(&state, &account, &token)
        }
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": format!("could not issue a token: {err}") })),
        )
            .into_response(),
    }
}

/// What a client is given once it is signed in, however it was.
pub(crate) fn signed_in(state: &AppState, account: &Account, token: &str) -> Response {
    // The sealed vault key rides along with the token. A client that signed in with the passphrase
    // has it in hand at exactly this moment and at no other — it is discarded immediately
    // afterwards, and a device paired by QR never sees it at all — so this is the one point where
    // it can unwrap the key that reads its settings. One that signed in with kolbxyz asks for the
    // passphrase next. Both fields are null on an account that has not enrolled a key yet, which is
    // the client's cue to generate one and enrol it.
    let (vault_salt, vault_key_wrapped) = state
        .db
        .vault_envelope(&account.username)
        .unwrap_or((None, None));

    let enrolment_owed = account.is_admin()
        && crate::auth::admin_totp_required()
        && !crate::auth::has_second_factor(state, &account.username);

    Json(json!({
        "username": account.username,
        "role": account.role.as_str(),
        "token": token,
        "vaultSalt": vault_salt,
        "vaultKeyWrapped": vault_key_wrapped,
        // True when this account may do nothing but enrol a second factor. The client uses it to go
        // straight to the enrolment screen instead of showing a dashboard whose every query is
        // about to be refused.
        "totpEnrolmentRequired": enrolment_owed,
    }))
    .into_response()
}
