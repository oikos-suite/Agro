//! Previewing and applying a batch of tag edits and renames.

use super::change::Change;
use super::plan::{plan, EditRequest};
use super::{failed, library_root, refuse, require_grant, Refusal};
use crate::auth::AuthedUser;
use crate::AppState;
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use std::path::PathBuf;

#[derive(Serialize, utoipa::ToSchema)]
pub struct Preview {
    /// What applying would do, in the order it would happen.
    pub changes: Vec<Change>,
}

/// What a batch would change, without changing anything.
#[utoipa::path(
    post,
    path = "/api/v1/edit/preview",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    request_body = EditRequest,
    responses(
        (status = 200, description = "The changes, moves first", body = Preview),
        (status = 400, description = "A file is missing, unreadable or cannot be filed", body = crate::openapi::ApiError),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn preview_batch(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Json(request): Json<EditRequest>,
) -> Result<Response, Refusal> {
    let root = library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let changes = planned(root, request).await?;
    Ok(Json(Preview { changes }).into_response())
}

/// Journals a batch and starts applying it: renames, rescan, tags, rescan.
#[utoipa::path(
    post,
    path = "/api/v1/edit/batches",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    request_body = EditRequest,
    responses(
        (status = 202, description = "Journaled and running; the outcome arrives as EDIT_BATCH on the socket", body = super::BatchStarted),
        (status = 400, description = "A file is missing, unreadable or cannot be filed, or nothing changes", body = crate::openapi::ApiError),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
        (status = 409, description = "Another batch is running", body = crate::openapi::ApiError),
    ),
)]
pub async fn apply_batch(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Json(request): Json<EditRequest>,
) -> Result<Response, Refusal> {
    let root = library_root(&state)?;
    let server_user = require_grant(&state, &headers, &user)?;
    // Taken before planning: the "before" side of every change must be what the files hold when
    // the batch runs, not what they held before another batch got to them.
    let guard = super::write_lock(&state)?;
    let label = request.label.clone();
    let changes = planned(root, request).await?;
    if changes.is_empty() {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "EDIT_NOTHING",
            "nothing in the batch changes anything",
        ));
    }
    let moves = changes.iter().any(Change::is_move);
    let retags = changes.iter().any(|c| !c.is_move());
    if moves && retags && state.storage.archive_hook.is_none() {
        // Without a rescan between them, the server sees each file vanish and a new one appear,
        // and its plays and stars go with the old one.
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "EDIT_NEEDS_HOOK",
            "renaming and retagging together needs AGRO_ARCHIVE_HOOK to rescan in between; \
             send the tag changes without organize, or set the hook up",
        ));
    }
    super::start(&state, &user, server_user, label, changes, guard)
}

async fn planned(root: PathBuf, request: EditRequest) -> Result<Vec<Change>, Refusal> {
    tokio::task::spawn_blocking(move || plan(&root, &request))
        .await
        .map_err(|e| failed(&e.to_string()))?
        .map_err(|reason| refuse(StatusCode::BAD_REQUEST, "EDIT_INVALID", &reason))
}
