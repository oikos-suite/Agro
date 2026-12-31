//! The routes of "Tidy up". All of them want the edit grant: the list spells out where files are.

use super::finding::{Finding, FindingKind};
use super::fixes::{gather, Accepted, Fixes};
use super::scan;
use super::state::{Outcome, Phase};
use crate::auth::AuthedUser;
use crate::db::library::album_key;
use crate::edit::{failed, library_root, refuse, require_grant, write_lock, Refusal};
use crate::AppState;
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};

const PAGE: u32 = 50;

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TidyStatus {
    /// What the check that is running is doing, or idle.
    pub phase: Phase,
    /// Songs looked at so far.
    pub done: u64,
    /// Songs in the library, once they are counted.
    pub total: u64,
    /// The folder being read.
    pub folder: String,
    /// Whether the last check was stopped before its end.
    pub cancelled: bool,
    /// Why the last check failed, if it did.
    pub error: Option<String>,
    /// The check whose problems are listed. Absent before the first one.
    pub last: Option<LastCheck>,
    /// The problems by kind, in the order to go through them, without the kinds that have none.
    pub kinds: Vec<KindTotal>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct LastCheck {
    /// Unix seconds.
    pub finished_at: i64,
    /// Songs in the library then.
    pub files: u64,
    /// Whether Agro may write to the library folder.
    pub writable: bool,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct KindTotal {
    pub kind: FindingKind,
    pub count: u64,
    /// How many of them have a suggested fix.
    pub fixable: u64,
}

fn unread(error: rusqlite::Error) -> Refusal {
    failed(&format!("the list of problems could not be read: {error}"))
}

fn status_of(state: &AppState) -> Result<TidyStatus, Refusal> {
    let progress = state.edit.tidy.progress();
    let counts = state.db.tidy_counts().map_err(unread)?;
    let kinds = FindingKind::ALL.into_iter().filter_map(|kind| {
        let found = counts.iter().find(|c| c.kind == kind.as_str())?;
        Some(KindTotal {
            kind,
            count: found.count,
            fixable: found.fixable,
        })
    });
    let last = state.db.tidy_scan().map_err(unread)?;
    Ok(TidyStatus {
        phase: progress.phase,
        done: progress.done,
        total: progress.total,
        folder: progress.folder,
        cancelled: progress.outcome == Some(Outcome::Cancelled),
        error: match progress.outcome {
            Some(Outcome::Failed(error)) => Some(error),
            _ => None,
        },
        last: last.map(|scan| LastCheck {
            finished_at: scan.finished_at,
            files: scan.files,
            writable: scan.writable,
        }),
        kinds: kinds.collect(),
    })
}

/// How the check is going, and how many problems the last one found.
#[utoipa::path(
    get,
    path = "/api/v1/edit/tidy",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 200, description = "Progress and counts", body = TidyStatus),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
        (status = 404, description = "No music server or library folder is set up", body = crate::openapi::ApiError),
    ),
)]
pub async fn tidy_status(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
) -> Result<Json<TidyStatus>, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    status_of(&state).map(Json)
}

/// Starts checking the library folder for problems. Reads only.
#[utoipa::path(
    post,
    path = "/api/v1/edit/tidy/check",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 202, description = "Running; read its progress from /api/v1/edit/tidy", body = TidyStatus),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
        (status = 409, description = "A check or a batch is already running", body = crate::openapi::ApiError),
    ),
)]
pub async fn start_tidy(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
) -> Result<(StatusCode, Json<TidyStatus>), Refusal> {
    let root = library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    // Not while a batch writes: files would be read half written. One that starts later is
    // followed by `scan::follow`.
    drop(write_lock(&state)?);
    if !state.edit.tidy.begin() {
        return Err(refuse(
            StatusCode::CONFLICT,
            "EDIT_CHECKING",
            "the library is already being checked",
        ));
    }
    scan::spawn(state.clone(), root);
    Ok((StatusCode::ACCEPTED, Json(status_of(&state)?)))
}

/// Stops the check that is running. The problems of the one before it stay listed.
#[utoipa::path(
    post,
    path = "/api/v1/edit/tidy/cancel",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 204, description = "Stopping, or nothing was running"),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn cancel_tidy(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
) -> Result<StatusCode, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    state.edit.tidy.cancel();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct FindingsQuery {
    pub kind: FindingKind,
    /// How many of them to pass over.
    #[serde(default)]
    pub offset: u32,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct FindingsPage {
    /// At most 50, the ones with a suggested fix first. Fewer than 50 means these are the last.
    pub findings: Vec<Finding>,
}

/// One page of the problems of a kind.
#[utoipa::path(
    get,
    path = "/api/v1/edit/tidy/findings",
    tag = "edit",
    security(("bearer_token" = [])),
    params(FindingsQuery, ("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 200, description = "The problems", body = FindingsPage),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn tidy_findings(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Query(query): Query<FindingsQuery>,
) -> Result<Json<FindingsPage>, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let mut findings = state
        .db
        .tidy_findings(query.kind.as_str(), query.offset, PAGE)
        .map_err(unread)?;
    for finding in &mut findings {
        if let (Some(by), Some(album)) = (&finding.album_artist, &finding.album) {
            let key = album_key(by, album);
            let known = state.db.cover_extension(&key).map_err(unread)?;
            finding.cover_key = known.map(|_| key);
        }
    }
    Ok(Json(FindingsPage { findings }))
}

/// The requests that fix the accepted problems, to preview and then apply as batches.
#[utoipa::path(
    post,
    path = "/api/v1/edit/tidy/fixes",
    tag = "edit",
    security(("bearer_token" = [])),
    params(("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    request_body = Accepted,
    responses(
        (status = 200, description = "Bodies for /api/v1/edit/preview and /api/v1/edit/batches", body = Fixes),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn tidy_fixes(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Json(accepted): Json<Accepted>,
) -> Result<Json<Fixes>, Refusal> {
    let root = library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let db = state.db.clone();
    tokio::task::spawn_blocking(move || gather(&db, &root, &accepted))
        .await
        .map_err(|e| failed(&e.to_string()))?
        .map(Json)
        .map_err(|error| failed(&error))
}
