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

#[derive(Deserialize, utoipa::IntoParams)]
pub struct LocateQuery {
    /// The album's id as `libraryAlbum` gives it: album artist, U+0001, album.
    pub album: String,
}

#[derive(Serialize, utoipa::ToSchema)]
pub struct AlbumFolders {
    /// Folders holding the album's archived tracks, most tracks first. Empty when none of its
    /// tracks are in the library folder.
    pub folders: Vec<String>,
}

/// The library folders an album's archived tracks are in, for the album page to open in the
/// editor. Behind the grant, like the listing: it spells out where files are.
#[utoipa::path(
    get,
    path = "/api/v1/edit/locate",
    tag = "edit",
    security(("bearer_token" = [])),
    params(LocateQuery, ("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    responses(
        (status = 200, description = "The album's folders", body = AlbumFolders),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
    ),
)]
pub async fn locate_album(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Query(query): Query<LocateQuery>,
) -> Result<Json<AlbumFolders>, Refusal> {
    library_root(&state)?;
    require_grant(&state, &headers, &user)?;
    let Some((album_artist, album)) = query.album.split_once('\u{1}') else {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "EDIT_INVALID",
            "not an album id",
        ));
    };
    let paths = state
        .db
        .album_archived_paths(album_artist, album)
        .map_err(|e| failed(&format!("the library index could not be read: {e}")))?;
    Ok(Json(AlbumFolders {
        folders: folders_by_count(&paths),
    }))
}

/// The distinct parent folders of `paths`, the one holding most of them first.
fn folders_by_count(paths: &[String]) -> Vec<String> {
    let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
    for path in paths {
        *counts.entry(super::change::parent_of(path)).or_default() += 1;
    }
    let mut folders: Vec<(String, usize)> = counts.into_iter().collect();
    folders.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    folders.into_iter().map(|(folder, _)| folder).collect()
}
