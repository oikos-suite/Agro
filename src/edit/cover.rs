//! Replacing an album's cover: the image beside its tracks and the one inside each of them.

use super::change::{Change, SetAside};
use super::files::{self, join};
use super::{failed, library_root, pictures, refuse, require_grant, tags, Refusal};
use crate::auth::AuthedUser;
use crate::AppState;
use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    response::Response,
};
use serde::Deserialize;
use std::path::Path;

/// File names servers look for beside the tracks, Navidrome's `CoverArtPriority` among them. Any
/// of them would be shown before the new cover, so all are set aside.
const FOLDER_COVER_STEMS: &[&str] = &["cover", "folder", "front", "album"];
const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp"];

/// Whether a file beside the tracks is one servers show as the album's cover.
pub fn is_beside(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.rsplit_once('.').is_some_and(|(stem, ext)| {
        FOLDER_COVER_STEMS.contains(&stem) && IMAGE_EXTENSIONS.contains(&ext)
    })
}

#[derive(Deserialize, utoipa::IntoParams)]
pub struct CoverQuery {
    /// The album's folder, relative to the library root.
    pub folder: String,
}

/// Sets a folder's cover from a JPEG or PNG sent as the request body.
#[utoipa::path(
    put,
    path = "/api/v1/edit/cover",
    tag = "edit",
    security(("bearer_token" = [])),
    params(CoverQuery, ("x-agro-edit-grant" = String, Header, description = "Grant from /api/v1/edit/unlock")),
    request_body(content = Vec<u8>, content_type = "image/jpeg", description = "A JPEG or PNG, at most 8 MiB"),
    responses(
        (status = 202, description = "Journaled and running", body = super::BatchStarted),
        (status = 400, description = "Not a JPEG or PNG, or not an album folder", body = crate::openapi::ApiError),
        (status = 403, description = "Editing is locked", body = crate::openapi::ApiError),
        (status = 409, description = "Another batch is running", body = crate::openapi::ApiError),
    ),
)]
pub async fn put_cover(
    State(state): State<AppState>,
    user: axum::Extension<AuthedUser>,
    headers: HeaderMap,
    Query(query): Query<CoverQuery>,
    body: Bytes,
) -> Result<Response, Refusal> {
    let root = library_root(&state)?;
    let server_user = require_grant(&state, &headers, &user)?;
    if body.len() > pictures::MAX_COVER_BYTES || pictures::sniff(&body).is_none() {
        return Err(refuse(
            StatusCode::BAD_REQUEST,
            "EDIT_INVALID",
            "a cover is a JPEG or PNG of at most 8 MiB",
        ));
    }
    let guard = super::write_lock(&state)?;
    let changes = tokio::task::spawn_blocking(move || plan(&root, &query.folder, &body))
        .await
        .map_err(|e| failed(&e.to_string()))?
        .map_err(|reason| refuse(StatusCode::BAD_REQUEST, "EDIT_INVALID", &reason))?;
    let label = Some("Cover".to_string());
    super::start(&state, &user, server_user, label, changes, guard)
}

fn plan(root: &Path, folder: &str, image: &[u8]) -> Result<Vec<Change>, String> {
    let (folder, absolute) = files::resolve(root, folder)?;
    if !absolute.is_dir() {
        return Err(format!("{folder} is not a folder"));
    }
    let listing = files::list(root, &folder)?;
    if listing.audio.is_empty() {
        return Err(format!("{folder} holds no tracks"));
    }
    let extension = pictures::sniff(image).ok_or("not a JPEG or PNG")?;
    let backup = pictures::stash(root, image)?;
    let mut changes = Vec::new();
    for name in &listing.audio {
        let path = join(&folder, name);
        let before = pictures::front_cover(&absolute.join(name))
            .map_err(|e| format!("{path}: {e}"))?
            .map(|bytes| pictures::stash(root, &bytes))
            .transpose()?;
        changes.push(Change::Cover {
            path,
            before,
            after: backup.clone(),
        });
    }
    let mut set_aside = Vec::new();
    for name in &listing.others {
        if is_beside(name) {
            let bytes = std::fs::read(absolute.join(name))
                .map_err(|e| format!("could not read {name}: {e}"))?;
            set_aside.push(SetAside {
                name: name.clone(),
                backup: pictures::stash(root, &bytes)?,
            });
        }
    }
    changes.push(Change::FolderCover {
        folder,
        set_aside,
        written: format!("cover.{extension}"),
        backup,
    });
    Ok(changes)
}

/// Brings the dashboard's own copy of each touched album's cover (`.covers`) in line with the
/// first track's embedded one, so the album page shows what the files now hold.
pub async fn refresh_cached(state: &AppState, root: &Path, changes: &[Change]) {
    let mut folders: Vec<String> = changes
        .iter()
        .filter(|c| !c.is_move())
        .map(Change::folder)
        .collect();
    folders.sort();
    folders.dedup();
    for folder in folders {
        let root = root.to_path_buf();
        let found = tokio::task::spawn_blocking(move || first_cover(&root, &folder)).await;
        let Ok(Some((album_artist, album, bytes, extension))) = found else {
            continue;
        };
        let key = crate::db::library::album_key(&album_artist, &album);
        for stale in ["jpg", "png"] {
            let _ = tokio::fs::remove_file(state.storage.cover_file(&key, stale)).await;
        }
        let path = state.storage.cover_file(&key, extension);
        if let Some(parent) = path.parent() {
            let _ = tokio::fs::create_dir_all(parent).await;
        }
        match tokio::fs::write(&path, &bytes).await {
            Ok(()) => {
                if let Err(err) = state.db.set_cover(&key, &album_artist, &album, extension) {
                    tracing::warn!("edit: could not record the cover of {album}: {err}");
                }
            }
            Err(err) => tracing::warn!("edit: could not cache the cover of {album}: {err}"),
        }
    }
}

type FoundCover = (String, String, Vec<u8>, &'static str);

fn first_cover(root: &Path, folder: &str) -> Option<FoundCover> {
    let listing = files::list(root, folder).ok()?;
    let first = root.join(folder).join(listing.audio.first()?);
    let values = tags::read(&first).ok()?.values;
    let album = values.album?;
    let album_artist = values.album_artist.or(values.artist)?;
    let bytes = pictures::front_cover(&first).ok()??;
    let extension = pictures::sniff(&bytes)?;
    Some((album_artist, album, bytes, extension))
}
