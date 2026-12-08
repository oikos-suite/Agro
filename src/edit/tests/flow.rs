//! Whole batches: planned, applied through the handlers, and undone.

use super::super::change::Change;
use super::super::plan::{plan, EditRequest, FileEdit};
use super::super::target::EditTarget;
use super::super::{steps, tags, EditState, TagPatch, GRANT_HEADER};
use super::*;
use crate::auth::AuthedUser;
use crate::db_identity::{AccountState, Role};
use crate::AppState;
use axum::extract::{Path as AxumPath, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use std::sync::Arc;

fn retitle(path: &str, title: &str) -> FileEdit {
    FileEdit {
        path: path.to_string(),
        tags: TagPatch {
            title: Some(title.to_string()),
            ..Default::default()
        },
    }
}

/// An album filed by hand, with lyrics and a folder cover beside it.
fn messy_album(root: &std::path::Path) {
    track(
        root,
        "incoming/one.wav",
        &values("Artist", "Album", "One", 1),
    );
    track(
        root,
        "incoming/two.wav",
        &values("Artist", "Album", "Two", 2),
    );
    std::fs::write(root.join("incoming/one.lrc"), "[00:00.00] la").unwrap();
    std::fs::write(root.join("incoming/folder.jpg"), jpeg(3)).unwrap();
}

#[test]
fn organizing_moves_tracks_and_takes_their_lyrics_and_cover_along() {
    let root = library("organize");
    messy_album(&root);
    let request = EditRequest {
        label: None,
        files: vec![
            retitle("incoming/one.wav", "First"),
            retitle("incoming/two.wav", "Two"),
        ],
        organize: true,
    };
    let changes = plan(&root, &request).unwrap();
    let moves: Vec<(&str, &str)> = changes
        .iter()
        .filter_map(|c| match c {
            Change::Move { from, to } => Some((from.as_str(), to.as_str())),
            _ => None,
        })
        .collect();
    assert_eq!(
        moves,
        vec![
            ("incoming/one.wav", "Artist/Album/01 - First.wav"),
            ("incoming/one.lrc", "Artist/Album/01 - First.lrc"),
            ("incoming/two.wav", "Artist/Album/02 - Two.wav"),
            ("incoming/folder.jpg", "Artist/Album/folder.jpg"),
        ]
    );
    // Only the retitled track is retagged, at its new place, after every move.
    let last = changes.last().unwrap();
    assert!(matches!(last, Change::Tags { path, .. } if path == "Artist/Album/01 - First.wav"));
    assert_eq!(changes.iter().filter(|c| !c.is_move()).count(), 1);

    for change in &changes {
        steps::apply(&root, change).unwrap();
    }
    let moved = tags::read(&root.join("Artist/Album/01 - First.wav"))
        .unwrap()
        .values;
    assert_eq!(moved.title.as_deref(), Some("First"));
    for change in changes.iter().rev() {
        steps::revert(&root, change).unwrap();
    }
    assert_eq!(
        tags::read(&root.join("incoming/one.wav")).unwrap().values,
        values("Artist", "Album", "One", 1)
    );
    assert!(root.join("incoming/folder.jpg").is_file());
}

#[test]
fn a_track_with_no_title_is_not_filed_under_a_made_up_one() {
    let root = library("untitled");
    track(&root, "x.wav", &values("Artist", "Album", "Song", 1));
    let request = EditRequest {
        label: None,
        files: vec![retitle("x.wav", "")],
        organize: true,
    };
    let refusal = plan(&root, &request).unwrap_err();
    assert!(refusal.contains("no title"), "{refusal}");
}

#[test]
fn a_file_changed_since_the_plan_is_refused_rather_than_overwritten() {
    let root = library("stale");
    track(&root, "x.wav", &values("Artist", "Album", "Song", 1));
    let request = EditRequest {
        label: None,
        files: vec![retitle("x.wav", "Mine")],
        organize: false,
    };
    let changes = plan(&root, &request).unwrap();
    tags::write(&root.join("x.wav"), &values("Artist", "Album", "Theirs", 1)).unwrap();
    assert!(steps::apply(&root, &changes[0]).is_err());
}

/// An `AppState` editing `root`, with `kim` holding a live grant.
fn editor(root: &std::path::Path) -> (AppState, Extension<AuthedUser>, HeaderMap) {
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

#[tokio::test]
async fn a_batch_applies_and_undoes_through_the_routes() {
    let root = library("routes");
    messy_album(&root);
    let (state, user, headers) = editor(&root);
    let request = || EditRequest {
        label: Some("Tidy".to_string()),
        files: vec![retitle("incoming/one.wav", "First")],
        organize: true,
    };

    let locked = super::super::apply_batch(
        State(state.clone()),
        user.clone(),
        HeaderMap::new(),
        Json(request()),
    )
    .await
    .into_response();
    assert_eq!(locked.status(), StatusCode::FORBIDDEN);

    let started = super::super::apply_batch(
        State(state.clone()),
        user.clone(),
        headers.clone(),
        Json(request()),
    )
    .await
    .into_response();
    assert_eq!(started.status(), StatusCode::ACCEPTED);
    let id = body(started).await["batchId"].as_str().unwrap().to_string();
    assert_eq!(settled(&state, &id).await, "applied");
    assert!(root.join("Artist/Album/01 - First.wav").is_file());
    // Two was left where it was, so the folder's cover stays with it.
    assert!(root.join("incoming/folder.jpg").is_file());

    let undo = super::super::undo_batch(
        State(state.clone()),
        user.clone(),
        headers.clone(),
        AxumPath(id.clone()),
    )
    .await
    .into_response();
    assert_eq!(undo.status(), StatusCode::ACCEPTED);
    assert_eq!(settled(&state, &id).await, "undone");
    assert_eq!(
        tags::read(&root.join("incoming/one.wav")).unwrap().values,
        values("Artist", "Album", "One", 1)
    );
    assert!(!root.join("Artist").exists(), "emptied folders are removed");

    let again = super::super::undo_batch(State(state), user, headers, AxumPath(id))
        .await
        .into_response();
    assert_eq!(again.status(), StatusCode::CONFLICT);
}

#[tokio::test]
async fn renaming_and_retagging_together_needs_a_rescan_hook() {
    let root = library("nohook");
    messy_album(&root);
    let (mut state, user, headers) = editor(&root);
    state.storage.archive_hook = None;
    let request = EditRequest {
        label: None,
        files: vec![retitle("incoming/one.wav", "First")],
        organize: true,
    };
    let refused = super::super::apply_batch(State(state), user, headers, Json(request))
        .await
        .into_response();
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    assert_eq!(body(refused).await["code"], "EDIT_NEEDS_HOOK");
    assert!(root.join("incoming/one.wav").is_file());
}
