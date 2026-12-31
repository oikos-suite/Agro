//! Editing the music library's metadata in place: tags, covers and file names.
//!
//! No Subsonic-compatible server writes tags. The Subsonic API reads the library and nothing more,
//! and Navidrome and Gonic never write to the music folder, by design. So the only honest write
//! path is the one uploads already use: Agro changes the files under `AGRO_LIBRARY_ROOT`, the folder
//! the server scans, and the archive hook tells the server to look again.
//!
//! Being signed in to Agro is not enough to rewrite files every listener shares. Editing is
//! unlocked by signing in to the music server itself with an account that administers it (see
//! [`unlock`]); the server answers, Agro keeps no password, and the grant it hands back lives in
//! memory only.
//!
//! Every batch is journaled before anything is touched ([`crate::db::edits`]), applied in the order
//! Navidrome asks for (moves, rescan, tags, rescan, see [`apply`]), and can be undone.

use crate::auth::AuthedUser;
use crate::rate_limit::FixedWindow;
use crate::AppState;
use axum::{
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use serde_json::json;
use std::sync::Arc;
use target::EditTarget;
use tokio::sync::{Mutex, OwnedMutexGuard};

mod apply;
mod change;
mod cover;
mod files;
mod folder;
mod grants;
mod hook;
mod pictures;
mod plan;
mod run;
mod steps;
mod subsonic;
mod tags;
mod target;
#[cfg(test)]
mod tests;
mod tidy;
mod undo;
mod unlock;

pub use apply::{__path_apply_batch, __path_preview_batch, apply_batch, preview_batch, Preview};
pub use change::{Change, SetAside};
pub use cover::{__path_put_cover, put_cover};
pub use folder::{
    __path_list_folder, __path_locate_album, list_folder, locate_album, AlbumFolders,
    FolderListing, TrackEntry,
};
pub use pictures::MAX_COVER_BYTES;
pub use plan::{EditRequest, FileEdit};
pub use tags::{TagPatch, TagValues};
pub use tidy::{
    __path_cancel_tidy, __path_start_tidy, __path_tidy_findings, __path_tidy_fixes,
    __path_tidy_status, cancel_tidy, start_tidy, tidy_findings, tidy_fixes, tidy_status, Accepted,
    Entry, EntryKind, Example, Finding, FindingKind, FindingsPage, Fixes, Found, Keys, KindTotal,
    LastCheck, Phase, SongCopy, Spelling, TidyStatus,
};
pub use undo::{
    __path_batch_changes, __path_list_batches, __path_undo_batch, batch_changes, list_batches,
    undo_batch, BatchSummary, JournaledChange,
};
pub use unlock::{
    __path_edit_status, __path_lock, __path_unlock, edit_status, lock, unlock, EditStatus,
    UnlockBody, Unlocked,
};

/// The header a dashboard sends its edit grant in. Separate from the bearer token on purpose: the
/// token says who is signed in to Agro, the grant says that person proved they run the server.
pub const GRANT_HEADER: &str = "x-agro-edit-grant";

/// Everything the editor keeps between requests.
pub struct EditState {
    /// `None` when the operator has not named a server, which leaves the editor off.
    pub target: Option<EditTarget>,
    pub grants: grants::GrantStore,
    /// Unlock attempts per Agro account, so a stolen Agro session cannot guess a server password.
    pub unlock_attempts: FixedWindow,
    /// One batch at a time: two batches renaming the same folder at once would journal a state
    /// neither of them left behind.
    writing: Arc<Mutex<()>>,
    /// The check for things to tidy that is running, if one is.
    tidy: tidy::TidyState,
}

impl EditState {
    pub fn from_env() -> Arc<Self> {
        Arc::new(Self::new(EditTarget::from_env()))
    }

    pub fn new(target: Option<EditTarget>) -> Self {
        EditState {
            target,
            grants: grants::GrantStore::default(),
            unlock_attempts: FixedWindow::new(),
            writing: Arc::new(Mutex::new(())),
            tidy: tidy::TidyState::default(),
        }
    }
}

/// A refused request: its status, a stable code the dashboard can branch on, and a sentence for
/// the person reading it.
#[derive(Debug)]
pub struct Refusal {
    status: StatusCode,
    code: &'static str,
    message: String,
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        let body = json!({ "error": self.message, "code": self.code });
        (self.status, Json(body)).into_response()
    }
}

fn refuse(status: StatusCode, code: &'static str, message: &str) -> Refusal {
    Refusal {
        status,
        code,
        message: message.to_string(),
    }
}

/// The library root, or the reason editing is unavailable.
fn library_root(state: &AppState) -> Result<std::path::PathBuf, Refusal> {
    if state.edit.target.is_none() {
        return Err(refuse(
            StatusCode::NOT_FOUND,
            "EDITOR_OFF",
            "no music server is set up for editing (AGRO_SUBSONIC_URL)",
        ));
    }
    state.storage.library_root.clone().ok_or_else(|| {
        refuse(
            StatusCode::NOT_FOUND,
            "EDITOR_OFF",
            "no library folder is set up (AGRO_LIBRARY_ROOT)",
        )
    })
}

/// The music-server account behind a request's grant, or a refusal.
fn require_grant(
    state: &AppState,
    headers: &HeaderMap,
    user: &AuthedUser,
) -> Result<String, Refusal> {
    let presented = headers
        .get(GRANT_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    state
        .edit
        .grants
        .check(presented, user.username())
        .ok_or_else(|| {
            refuse(
                StatusCode::FORBIDDEN,
                "EDIT_LOCKED",
                "editing is locked: sign in to the music server first",
            )
        })
}

/// The editor's write lock, or a refusal if a batch is already running.
fn write_lock(state: &AppState) -> Result<OwnedMutexGuard<()>, Refusal> {
    state.edit.writing.clone().try_lock_owned().map_err(|_| {
        refuse(
            StatusCode::CONFLICT,
            "EDIT_BUSY",
            "another batch is still running; try again once it has finished",
        )
    })
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct BatchStarted {
    pub batch_id: String,
}

/// Journals a planned batch and sets it running.
fn start(
    state: &AppState,
    user: &AuthedUser,
    server_user: String,
    label: Option<String>,
    changes: Vec<change::Change>,
    guard: OwnedMutexGuard<()>,
) -> Result<Response, Refusal> {
    let batch = crate::db::edits::BatchRow {
        id: uuid::Uuid::new_v4().to_string(),
        account: user.username().to_string(),
        server_user,
        label: label.map(|l| l.trim().chars().take(120).collect()),
        created_at: chrono::Utc::now().timestamp(),
        state: crate::db::edits::BatchState::Applying.as_str().to_string(),
        note: None,
    };
    state
        .db
        .insert_edit_batch(&batch, &changes)
        .map_err(|e| failed(&format!("the batch could not be journaled: {e}")))?;
    let id = batch.id;
    run::spawn_apply(state.clone(), batch.account, id.clone(), changes, guard);
    Ok(accepted(id))
}

fn accepted(batch_id: String) -> Response {
    (StatusCode::ACCEPTED, Json(BatchStarted { batch_id })).into_response()
}

/// Something on this side broke: the journal, or a blocking task.
fn failed(message: &str) -> Refusal {
    refuse(StatusCode::INTERNAL_SERVER_ERROR, "EDIT_FAILED", message)
}
