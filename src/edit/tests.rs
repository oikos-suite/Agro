//! The editor's tests: the pieces on their own, then whole batches against a real folder.

mod flow;
mod handlers;
mod locate;
mod pieces;
mod tidy;

use super::target::EditTarget;
use super::{EditState, GRANT_HEADER};
use crate::auth::AuthedUser;
use crate::db::identity::{AccountState, Role};
use crate::AppState;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::Extension;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A fresh, empty library root under the system temp folder.
fn library(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "agro-edit-{name}-{}-{}",
        std::process::id(),
        uuid::Uuid::new_v4()
    ));
    std::fs::create_dir_all(&root).unwrap();
    root
}

/// A tenth of a second of silent mono WAV: the smallest file lofty will read and tag.
fn wav() -> Vec<u8> {
    let samples = 800u32;
    let data_len = samples * 2;
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&8000u32.to_le_bytes());
    bytes.extend_from_slice(&16000u32.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.resize(bytes.len() + data_len as usize, 0);
    bytes
}

/// Writes a tagged track at `relative` under `root`.
fn track(root: &Path, relative: &str, values: &super::TagValues) {
    let path = root.join(relative);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, wav()).unwrap();
    super::tags::write(&path, values).unwrap();
}

fn values(artist: &str, album: &str, title: &str, track_no: u32) -> super::TagValues {
    super::TagValues {
        title: Some(title.to_string()),
        artist: Some(artist.to_string()),
        album: Some(album.to_string()),
        track_no: Some(track_no),
        ..Default::default()
    }
}

/// The smallest valid-looking JPEG header lofty accepts as a picture.
fn jpeg(fill: u8) -> Vec<u8> {
    let mut bytes = vec![
        0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F', 0x00,
    ];
    bytes.resize(64, fill);
    bytes.extend_from_slice(&[0xFF, 0xD9]);
    bytes
}

/// An `AppState` editing `root`, with `kim` holding a live grant.
fn editor(root: &Path) -> (AppState, Extension<AuthedUser>, HeaderMap) {
    let db = crate::db::Db::new_in_memory().unwrap();
    let account = db
        .create_account("kim", "kim-pass", Role::Admin, AccountState::Active)
        .unwrap();
    let mut state = crate::login::tests::test_state(db);
    state.storage.library_root = Some(root.to_path_buf());
    state.storage.archive_hook = Some("true".to_string());
    let target = EditTarget::parse("http://navidrome.invalid:4533", Some("Home")).unwrap();
    state.edit = Arc::new(EditState::new(Some(target)));
    let grant = state.edit.grants.issue("kim", "admin");
    let mut headers = HeaderMap::new();
    headers.insert(GRANT_HEADER, grant.parse().unwrap());
    let user = AuthedUser {
        account,
        device_label: String::new(),
        token_hash: String::new(),
    };
    (state, Extension(user), headers)
}

async fn body(response: Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

/// Waits for the batch to leave `applying`/`undoing`, as the background task finishes it.
async fn settled(state: &AppState, id: &str) -> String {
    for _ in 0..200 {
        let rows = state.db.edit_batches(10).unwrap();
        let row = rows.iter().find(|r| r.id == id).unwrap();
        if !matches!(row.state.as_str(), "applying" | "undoing") {
            return row.state.clone();
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("batch {id} never finished");
}
