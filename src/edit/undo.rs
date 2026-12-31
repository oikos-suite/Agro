//! The edit history, and undoing the newest batch in it.

use super::change::Change;
use super::{failed, library_root, refuse, require_grant, run, Refusal};
use crate::auth::AuthedUser;
use crate::db::edits::{BatchState, HISTORY_LIMIT};
use crate::AppState;
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::Response,
    Json,
};
use serde::Serialize;

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchSummary {
    pub id: String,
    /// The Agro account that sent the batch.
    pub account: String,
    /// The music-server account it was signed with.
    pub server_user: String,
    pub label: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
    /// applying, applied, failed, undoing or undone.
    pub state: String,
    /// Why it failed, or what to know about how it went.
    pub note: Option<String>,
    /// Whether this is the batch undo would reverse.
    pub undoable: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct JournaledChange {
    pub change: Change,
    /// Whether the change is in effect now.
    pub done: bool,
}

/// The newest batches, newest first.
#[utoipa::path(
    get,
    path = "/api/v1/edit/batches",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 200, description = "Batches, newest first", body = Vec<BatchSummary>),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn list_batches(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
) -> Result<Json<Vec<BatchSummary>>, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let journal = |e: rusqlite::Error| failed(&format!("the journal could not be read: {e}"));
    let latest = state.db.latest_live_edit_batch().map_err(journal)?;
    let rows = state.db.edit_batches(HISTORY_LIMIT).map_err(journal)?;
    Ok(Json(
        rows.into_iter()
            .map(|row| BatchSummary {
                undoable: latest.as_deref() == Some(row.id.as_str()),
                id: row.id,
                account: row.account,
                server_user: row.server_user,
                label: row.label,
                created_at: row.created_at,
                state: row.state,
                note: row.note,
            })
            .collect(),
    ))
}

/// One batch's changes, in the order they ran.
#[utoipa::path(
    get,
    path = "/api/v1/edit/batches/{id}",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("id" = String, Path), ("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 200, description = "The batch's changes", body = Vec<JournaledChange>),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn batch_changes(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Json<Vec<JournaledChange>>, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let changes = state
        .db
        .edit_changes(&id)
        .map_err(|e| failed(&format!("the journal could not be read: {e}")))?;
    Ok(Json(
        changes
            .into_iter()
            .map(|(change, done)| JournaledChange { change, done })
            .collect(),
    ))
}

/// Undoes a batch, which must be the newest one not yet undone.
///
/// Newest first, always: undoing an older batch under a newer one would restore tags the newer one
/// has since changed, and the files would end up as neither batch left them.
#[utoipa::path(
    post,
    path = "/api/v1/edit/batches/{id}/undo",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("id" = String, Path), ("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 202, description = "Undoing; the outcome arrives as EDIT_BATCH on the socket", body = super::BatchStarted),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
        (status = 409, description = "Another batch is running, or a newer batch must be undone first", body = crate::openapi::ApiError),
    ),
)]
pub async fn undo_batch(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let guard = super::write_lock(&state)?;
    let journal = |e: rusqlite::Error| failed(&format!("the journal could not be used: {e}"));
    let latest = state.db.latest_live_edit_batch().map_err(journal)?;
    if latest.as_deref() != Some(id.as_str()) {
        return Err(refuse(
            StatusCode::CONFLICT,
            "EDIT_NOT_LATEST",
            "only the newest batch that is not undone can be undone",
        ));
    }
    state
        .db
        .set_edit_batch_state(&id, BatchState::Undoing, None)
        .map_err(journal)?;
    run::spawn_undo(
        state.clone(),
        user.username().to_string(),
        id.clone(),
        guard,
    );
    Ok(super::accepted(id))
}
