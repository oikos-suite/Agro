//! Listing a library folder with each track's tags, for the editor to show.

use super::files;
use super::{failed, library_root, refuse, require_grant, tags, Refusal, TagValues};
use crate::auth::AuthedUser;
use crate::AppState;
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Tags are read from every track listed; past this many a folder is not an album.
const MAX_TRACKS: usize = 500;

#[derive(Deserialize, utoipa::IntoParams)]
pub struct FolderQuery {
    /// Relative to the library root; empty or absent for the root itself.
    #[serde(default)]
    pub path: String,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct FolderListing {
    pub path: String,
    pub folders: Vec<String>,
    pub tracks: Vec<TrackEntry>,
    /// Everything else: covers, booklets, cue sheets.
    pub others: Vec<String>,
}

#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TrackEntry {
    pub name: String,
    pub path: String,
    pub tags: Option<TagValues>,
    pub duration_ms: Option<u64>,
    pub has_cover: bool,
    /// Why the tags could not be read, when they could not.
    pub error: Option<String>,
}

/// A folder's subfolders, tracks with their tags, and other files.
#[utoipa::path(
    get,
    path = "/api/v1/edit/folder",
    tag = "edit",
    security(("bearer_token" = [])),
    params(FolderQuery, ("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 200, description = "The folder's contents", body = FolderListing),
        (status = 400, description = "Not a library folder, or too many tracks", body = crate::openapi::ApiError),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn list_folder(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Query(query): Query<FolderQuery>,
) -> Result<Json<FolderListing>, Refusal> {
    let root = library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let listing = tokio::task::spawn_blocking(move || listing(&root, &query.path))
        .await
        .map_err(|e| failed(&e.to_string()))?
        .map_err(|reason| refuse(StatusCode::BAD_REQUEST, "EDIT_INVALID", &reason))?;
    Ok(Json(listing))
}

fn listing(root: &Path, folder: &str) -> Result<FolderListing, String> {
    let (path, absolute) = files::resolve(root, folder)?;
    let listing = files::list(root, &path)?;
    if listing.audio.len() > MAX_TRACKS {
        return Err(format!(
            "{path} holds {} tracks; the editor opens folders of at most {MAX_TRACKS}",
            listing.audio.len()
        ));
    }
    let tracks = listing
        .audio
        .into_iter()
        .map(|name| {
            let read = tags::read(&absolute.join(&name));
            let path = files::join(&path, &name);
            match read {
                Ok(file) => TrackEntry {
                    name,
                    path,
                    tags: Some(file.values),
                    duration_ms: Some(file.duration_ms),
                    has_cover: file.has_cover,
                    error: None,
                },
                Err(error) => TrackEntry {
                    name,
                    path,
                    tags: None,
                    duration_ms: None,
                    has_cover: false,
                    error: Some(error),
                },
            }
        })
        .collect();
    Ok(FolderListing {
        path,
        folders: listing.folders,
        tracks,
        others: listing.others,
    })
}
