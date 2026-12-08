//! Unlocking the editor by signing in to the music server, and locking it again.

use super::subsonic::{verify_admin, VerifyError};
use super::{grants, refuse, Refusal, GRANT_HEADER};
use crate::auth::AuthedUser;
use crate::AppState;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Sign-in attempts per Agro account per window. A person mistypes a few times; a script guessing
/// the server's admin password through a stolen Agro session gets nowhere at this rate.
const ATTEMPTS: usize = 5;
const ATTEMPT_WINDOW: Duration = Duration::from_secs(15 * 60);

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct EditStatus {
    /// Whether this Agro has a music server and a library folder to edit.
    pub available: bool,
    /// The music server's name, as the operator set it.
    pub server: Option<String>,
    /// Whether the grant sent with this request is live.
    pub unlocked: bool,
    /// The music-server account the grant was issued for.
    pub server_user: Option<String>,
}

/// Whether editing is set up, and whether this tab has unlocked it.
#[utoipa::path(
    get,
    path = "/api/v1/edit/status",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = Option<String>, Header, description = "Grant from /api/v1/edit/unlock, if the tab has one")),
    responses((status = 200, description = "The editor's state for this tab", body = EditStatus)),
)]
pub async fn edit_status(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
) -> Json<EditStatus> {
    let available = super::library_root(&state).is_ok();
    let server_user = super::require_grant(&state, &headers, &user).ok();
    Json(EditStatus {
        available,
        server: state.edit.target.as_ref().map(|t| t.name.clone()),
        unlocked: server_user.is_some(),
        server_user,
    })
}

#[derive(Deserialize, utoipa::ToSchema)]
pub struct UnlockBody {
    /// A music-server account with admin rights.
    pub username: String,
    /// Sent once to the music server, as a salted token, and never kept.
    pub password: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct Unlocked {
    /// Send it back in the `x-agro-edit-grant` header. Kept in memory only.
    pub grant: String,
    pub server: String,
    pub server_user: String,
    /// The grant lapses after this many minutes unused.
    pub idle_minutes: u64,
}

/// Signs in to the music server with an admin account, and unlocks editing for this tab.
#[utoipa::path(
    post,
    path = "/api/v1/edit/unlock",
    tag = "edit",
    security(("bearer_token" = [])),
    request_body = UnlockBody,
    responses(
        (status = 200, description = "Unlocked", body = Unlocked),
        (status = 401, description = "The music server refused the username or password", body = crate::openapi::ApiError),
        (status = 403, description = "The account does not administer the music server", body = crate::openapi::ApiError),
        (status = 404, description = "No music server is set up for editing", body = crate::openapi::ApiError),
        (status = 429, description = "Too many attempts", body = crate::openapi::ApiError),
        (status = 502, description = "The music server could not be asked", body = crate::openapi::ApiError),
    ),
)]
pub async fn unlock(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    Json(body): Json<UnlockBody>,
) -> Result<Json<Unlocked>, Refusal> {
    super::library_root(&state)?;
    let Some(target) = state.edit.target.as_ref() else {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "EDITOR_OFF",
            "no music server is set up",
        ));
    };
    let username = body.username.trim();
    if username.is_empty() || body.password.is_empty() {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "EDIT_INVALID",
            "a username and a password are needed",
        ));
    }
    let allowed = state
        .edit
        .unlock_attempts
        .charge(user.username(), 1, ATTEMPTS, ATTEMPT_WINDOW);
    if !allowed {
        return Err(refuse(
            StatusCode::TOO_MANY_REQUESTS,
            "EDIT_TOO_MANY_ATTEMPTS",
            "too many sign-in attempts; try again in a few minutes",
        ));
    }
    verify_admin(&state.http_client, target, username, &body.password)
        .await
        .map_err(|error| match error {
            VerifyError::BadCredentials => refuse(
                StatusCode::UNAUTHORIZED,
                "EDIT_BAD_CREDENTIALS",
                "the music server refused that username or password",
            ),
            VerifyError::NotAdmin => refuse(
                StatusCode::FORBIDDEN,
                "EDIT_NOT_ADMIN",
                "that account does not administer the music server",
            ),
            VerifyError::Unreachable(reason) => refuse(
                StatusCode::BAD_GATEWAY,
                "EDIT_SERVER_UNREACHABLE",
                &format!("the music server could not be asked: {reason}"),
            ),
        })?;
    tracing::info!(
        "edit: {} unlocked editing as {username} on {}",
        user.username(),
        target.name
    );
    Ok(Json(Unlocked {
        grant: state.edit.grants.issue(user.username(), username),
        server: target.name.clone(),
        server_user: username.to_string(),
        idle_minutes: grants::IDLE.as_secs() / 60,
    }))
}

/// Forgets this tab's grant.
#[utoipa::path(
    post,
    path = "/api/v1/edit/lock",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "The grant to forget")),
    responses((status = 204, description = "Locked")),
)]
pub async fn lock(headers: HeaderMap, State(state): State<AppState>) -> StatusCode {
    if let Some(grant) = headers.get(GRANT_HEADER).and_then(|v| v.to_str().ok()) {
        state.edit.grants.revoke(grant);
    }
    StatusCode::NO_CONTENT
}
