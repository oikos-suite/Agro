//! Finding an album's folder from the library index.

use super::*;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::IntoResponse;

#[tokio::test]
async fn an_album_is_found_in_the_folder_holding_most_of_it() {
    let root = library("locate");
    let (state, user, headers) = editor(&root);
    for (hash, path) in [
        ("a", "A/Rec/1.flac"),
        ("b", "A/Rec/2.flac"),
        ("c", "Loose/3.flac"),
    ] {
        let track = crate::db::library::LibraryTrack {
            content_hash: hash.to_string(),
            title: hash.to_string(),
            artist: "A".to_string(),
            album: Some("Rec".to_string()),
            album_artist: None,
            track_no: None,
            disc_no: None,
            year: None,
            genre: None,
            duration_ms: 1000,
            size_bytes: 1,
            format: None,
            bitrate_kbps: None,
            archived_path: Some(path.to_string()),
        };
        state.db.upsert_library_track(&track).unwrap();
    }
    let locate = |album: &str| {
        let query = Query(crate::edit::folder::LocateQuery {
            album: album.to_string(),
        });
        crate::edit::locate_album(State(state.clone()), user.clone(), headers.clone(), query)
    };
    assert_eq!(
        locate("A\u{1}Rec").await.unwrap().0.folders,
        vec!["A/Rec", "Loose"]
    );
    assert!(locate("A\u{1}Other").await.unwrap().0.folders.is_empty());
    assert_eq!(
        locate("no separator").await.into_response().status(),
        StatusCode::BAD_REQUEST
    );
}
