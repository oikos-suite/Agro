//! The routes around a batch: unlocking, status, listing, covers, history.

use super::flow::messy_album;
use super::*;
use crate::edit::subsonic::token_for;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use std::collections::HashMap;

/// A music server on localhost that knows `admin` and `listener`, both with password `secret`.
async fn fake_server() -> String {
    async fn get_user(Query(q): Query<HashMap<String, String>>) -> Json<serde_json::Value> {
        let user = q.get("u").cloned().unwrap_or_default();
        let signed = q.get("t") == Some(&token_for("secret", &q["s"]));
        let answer = match (user.as_str(), signed) {
            ("admin", true) => serde_json::json!({"status": "ok", "user": {"adminRole": true}}),
            ("listener", true) => {
                serde_json::json!({"status": "ok", "user": {"adminRole": false}})
            }
            _ => serde_json::json!({"status": "failed", "error": {"code": 40}}),
        };
        Json(serde_json::json!({ "subsonic-response": answer }))
    }
    let app = axum::Router::new().route("/rest/getUser.view", axum::routing::get(get_user));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}/")
}

fn pointed_at(state: &mut AppState, url: &str) {
    let target = EditTarget::parse(url, Some("Home")).unwrap();
    state.edit = Arc::new(EditState::new(Some(target)));
    state.http_client = reqwest::Client::builder().no_proxy().build().unwrap();
}

async fn try_unlock(
    state: &AppState,
    user: &Extension<AuthedUser>,
    name: &str,
    pass: &str,
) -> StatusCode {
    let body = crate::edit::UnlockBody {
        username: name.to_string(),
        password: pass.to_string(),
    };
    crate::edit::unlock(State(state.clone()), user.clone(), Json(body))
        .await
        .into_response()
        .status()
}

#[tokio::test]
async fn only_an_admin_of_the_music_server_unlocks_editing() {
    let root = library("unlock");
    let (mut state, user, _) = editor(&root);
    pointed_at(&mut state, &fake_server().await);
    assert_eq!(
        try_unlock(&state, &user, "admin", "wrong").await,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        try_unlock(&state, &user, "listener", "secret").await,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        try_unlock(&state, &user, "", "secret").await,
        StatusCode::BAD_REQUEST
    );

    let body = crate::edit::UnlockBody {
        username: "admin".to_string(),
        password: "secret".to_string(),
    };
    let unlocked = crate::edit::unlock(State(state.clone()), user.clone(), Json(body))
        .await
        .unwrap()
        .0;
    assert_eq!(unlocked.server_user, "admin");
    let mut headers = HeaderMap::new();
    headers.insert(GRANT_HEADER, unlocked.grant.parse().unwrap());
    let status =
        crate::edit::edit_status(State(state.clone()), user.clone(), headers.clone()).await;
    assert!(status.available && status.unlocked);
    assert_eq!(status.server.as_deref(), Some("Home"));

    crate::edit::lock(headers.clone(), State(state.clone())).await;
    let status = crate::edit::edit_status(State(state.clone()), user.clone(), headers).await;
    assert!(!status.unlocked);

    // Three attempts so far (the empty name never reached the server); five are allowed.
    for _ in 0..2 {
        let status = try_unlock(&state, &user, "admin", "wrong").await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
    let status = try_unlock(&state, &user, "admin", "secret").await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
}

#[tokio::test]
async fn an_unreachable_server_is_said_so() {
    let root = library("unreachable");
    let (mut state, user, _) = editor(&root);
    // A port nothing listens on: bound, then closed.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    pointed_at(&mut state, &format!("http://127.0.0.1:{port}/"));
    assert_eq!(
        try_unlock(&state, &user, "admin", "secret").await,
        StatusCode::BAD_GATEWAY
    );
}

#[tokio::test]
async fn without_a_server_or_a_folder_the_editor_is_off() {
    let root = library("off");
    let (mut state, user, headers) = editor(&root);
    state.storage.library_root = None;
    let status =
        crate::edit::edit_status(State(state.clone()), user.clone(), headers.clone()).await;
    assert!(!status.available);
    let query = Query(crate::edit::folder::FolderQuery {
        path: String::new(),
    });
    let refused = crate::edit::list_folder(State(state), user, headers, query).await;
    assert_eq!(refused.into_response().status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_folder_lists_its_tracks_with_their_tags() {
    let root = library("listing");
    messy_album(&root);
    std::fs::create_dir_all(root.join(".agro-edits")).unwrap();
    std::fs::write(root.join("incoming/broken.flac"), b"not audio").unwrap();
    let (state, user, headers) = editor(&root);
    let list = |path: &str| {
        let query = Query(crate::edit::folder::FolderQuery {
            path: path.to_string(),
        });
        crate::edit::list_folder(State(state.clone()), user.clone(), headers.clone(), query)
    };
    let top = list("").await.unwrap().0;
    assert_eq!(top.folders, vec!["incoming"]);
    let album = list("incoming").await.unwrap().0;
    let names: Vec<_> = album.tracks.iter().map(|t| t.name.as_str()).collect();
    assert_eq!(names, vec!["broken.flac", "one.wav", "two.wav"]);
    assert!(album.tracks[0].error.is_some() && album.tracks[0].tags.is_none());
    assert_eq!(
        album.tracks[1].tags,
        Some(values("Artist", "Album", "One", 1))
    );
    assert_eq!(album.others, vec!["folder.jpg", "one.lrc"]);
    let outside = list("../etc").await;
    assert_eq!(outside.into_response().status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_cover_is_applied_listed_and_undone() {
    let root = library("cover");
    messy_album(&root);
    let (state, user, headers) = editor(&root);
    let query = || {
        Query(crate::edit::cover::CoverQuery {
            folder: "incoming".to_string(),
        })
    };
    let bad = crate::edit::put_cover(
        State(state.clone()),
        user.clone(),
        headers.clone(),
        query(),
        axum::body::Bytes::from_static(b"GIF89a"),
    )
    .await;
    assert_eq!(bad.into_response().status(), StatusCode::BAD_REQUEST);

    let started = crate::edit::put_cover(
        State(state.clone()),
        user.clone(),
        headers.clone(),
        query(),
        axum::body::Bytes::from(jpeg(7)),
    )
    .await
    .into_response();
    assert_eq!(started.status(), StatusCode::ACCEPTED);
    let id = body(started).await["batchId"].as_str().unwrap().to_string();
    assert_eq!(settled(&state, &id).await, "applied");
    assert_eq!(
        std::fs::read(root.join("incoming/cover.jpg")).unwrap(),
        jpeg(7)
    );
    assert!(
        !root.join("incoming/folder.jpg").exists(),
        "the old cover is set aside"
    );
    let embedded = crate::edit::pictures::front_cover(&root.join("incoming/one.wav")).unwrap();
    assert_eq!(embedded, Some(jpeg(7)));
    let key = crate::db::library::album_key("Artist", "Album");
    assert_eq!(
        std::fs::read(state.storage.cover_file(&key, "jpg")).unwrap(),
        jpeg(7)
    );

    let history = crate::edit::list_batches(State(state.clone()), user.clone(), headers.clone())
        .await
        .unwrap()
        .0;
    assert!(history[0].undoable && history[0].label.as_deref() == Some("Cover"));
    let changes = crate::edit::batch_changes(
        State(state.clone()),
        user.clone(),
        headers.clone(),
        AxumPath(id.clone()),
    )
    .await
    .unwrap()
    .0;
    assert_eq!(changes.len(), 3);
    assert!(changes.iter().all(|c| c.done));

    let undo = crate::edit::undo_batch(State(state.clone()), user, headers, AxumPath(id.clone()));
    assert_eq!(undo.await.into_response().status(), StatusCode::ACCEPTED);
    assert_eq!(settled(&state, &id).await, "undone");
    assert_eq!(
        std::fs::read(root.join("incoming/folder.jpg")).unwrap(),
        jpeg(3)
    );
    assert!(!root.join("incoming/cover.jpg").exists());
    let embedded = crate::edit::pictures::front_cover(&root.join("incoming/one.wav")).unwrap();
    assert_eq!(embedded, None);
}

#[tokio::test]
async fn one_batch_at_a_time() {
    let root = library("busy");
    messy_album(&root);
    let (state, user, headers) = editor(&root);
    let _running = crate::edit::write_lock(&state).ok().unwrap();
    let request = crate::edit::EditRequest {
        label: None,
        files: vec![super::flow::retitle("incoming/one.wav", "First")],
        organize: false,
    };
    let preview = crate::edit::preview_batch(
        State(state.clone()),
        user.clone(),
        headers.clone(),
        Json(crate::edit::EditRequest {
            label: None,
            files: vec![super::flow::retitle("incoming/one.wav", "First")],
            organize: false,
        }),
    )
    .await
    .into_response();
    assert_eq!(preview.status(), StatusCode::OK);
    assert_eq!(body(preview).await["changes"][0]["kind"], "tags");
    let busy = crate::edit::apply_batch(State(state), user, headers, Json(request)).await;
    assert_eq!(busy.into_response().status(), StatusCode::CONFLICT);
}
