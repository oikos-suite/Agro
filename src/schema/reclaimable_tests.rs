//! A device is told to delete its copy of a song only while the server really has one.

use crate::auth::AuthedUser;
use crate::db::identity::{AccountState, Role};
use crate::db::library::LibraryTrack;
use crate::db::Db;
use crate::storage::Storage;
use crate::{Mutation, Query};
use async_graphql::{EmptySubscription, Request, Schema};

fn track(hash: &str, size_bytes: i64) -> LibraryTrack {
    LibraryTrack {
        content_hash: hash.repeat(64),
        title: hash.to_string(),
        artist: "Somebody".to_string(),
        album: None,
        album_artist: None,
        track_no: None,
        disc_no: None,
        year: None,
        genre: None,
        duration_ms: 1000,
        size_bytes,
        format: None,
        bitrate_kbps: None,
        archived_path: None,
    }
}

/// The titles `reclaimable` answers with, for a phone that holds everything in the index.
async fn reclaimable(db: &Db, library_root: Option<std::path::PathBuf>) -> Vec<String> {
    let storage = Storage {
        library_root,
        ..Storage::for_tests()
    };
    let schema = Schema::build(Query::default(), Mutation::default(), EmptySubscription)
        .data(db.clone())
        .data(storage)
        .finish();
    let asked = Request::new(r#"{ reclaimable(userId: "ada", deviceId: "phone") { title } }"#)
        .data(AuthedUser {
            account: db.account("ada").unwrap().unwrap(),
            device_label: String::new(),
            token_hash: String::new(),
        });
    let response = schema.execute(asked).await;
    assert!(response.errors.is_empty(), "{:?}", response.errors);
    let data = response.data.into_json().unwrap();
    let tracks = data["reclaimable"].as_array().unwrap();
    tracks
        .iter()
        .map(|track| track["title"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn only_what_the_disk_still_holds_whole_can_go() {
    let root = std::env::temp_dir().join(format!("agro-reclaim-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(root.join("whole.flac"), b"12345").unwrap();
    std::fs::write(root.join("short.flac"), b"12").unwrap();

    let db = Db::new_in_memory().unwrap();
    db.create_account("ada", "ada-pass", Role::Member, AccountState::Active)
        .unwrap();
    for (hash, path) in [
        ("a", Some("whole.flac")),
        ("b", Some("short.flac")),
        ("c", Some("gone.flac")),
        ("d", Some("../elsewhere.flac")),
        ("e", None),
    ] {
        let track = track(hash, 5);
        db.upsert_library_track(&track).unwrap();
        db.upsert_holding("ada", "phone", &track.content_hash, None)
            .unwrap();
        if let Some(path) = path {
            db.set_archived_path(&track.content_hash, path).unwrap();
        }
    }

    assert_eq!(reclaimable(&db, Some(root.clone())).await, ["a"]);
    assert!(reclaimable(&db, None).await.is_empty(), "index only");
    std::fs::remove_dir_all(&root).unwrap();
}
