//! What a query costs before it reads a row: compiling it, and finding where to start.

use std::collections::BTreeSet;

use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::trace::{TraceEvent, TraceEventCodes};

use crate::db::identity::{AccountState, Role};
use crate::db::jam::JamMode;
use crate::db::library::LibraryTrack;
use crate::db::playlist_edits::PlaylistEdit;
use crate::db::playlist_items::NewPlaylistItem;
use crate::db::*;
use crate::playlists::visibility::PlaylistVisibility;

type Log = Arc<Mutex<Vec<String>>>;

/// Two friends, on a database set up the way a real one is. It has no readers, so that every
/// statement goes through the one connection the tests watch.
fn two_friends() -> (Db, String) {
    let conn = Connection::open_in_memory().unwrap();
    pool::tune_common(&conn).unwrap();
    let db = Db {
        conn: Arc::new(Mutex::new(conn)),
        readers: Arc::new(pool::ReadPool::empty()),
    };
    db.init_schema().unwrap();
    db.migrate().unwrap();
    for name in ["alpha", "bravo"] {
        db.create_account(
            name,
            "correct horse battery",
            Role::Member,
            AccountState::Active,
        )
        .unwrap();
    }
    db.send_friend_request("alpha", "bravo").unwrap();
    db.accept_friend_request("bravo", "alpha").unwrap();
    let token = db.mint_device_token("alpha", "phone").unwrap();
    (db, token)
}

/// What a connected device keeps asking for, with values that differ from one `turn` to the next.
fn everyday_calls(db: &Db, token: &str, turn: i64) {
    // A heartbeat, and everything it checks.
    db.account_for_token(token).unwrap().unwrap();
    db.token_is_live(&crate::credentials::hash_token(token))
        .unwrap();
    db.upsert_node(
        "phone",
        "alpha",
        NodeName::KeepOr("Phone"),
        "wanda",
        None,
        None,
    )
    .unwrap();
    db.update_handoff(
        "alpha", "uri", "Title", "Artist", None, None, turn, 1000, true, "phone", None, None, None,
        None, None,
    )
    .unwrap();
    db.get_handoff("alpha").unwrap().unwrap();
    db.friends("alpha").unwrap();
    db.friend_state("alpha", "bravo").unwrap().unwrap();
    db.device_keys_for("bravo").unwrap();

    // A device reporting what it holds.
    let hash = format!("hash-{turn}");
    db.upsert_library_track(&LibraryTrack {
        content_hash: hash.clone(),
        title: format!("Song {turn}"),
        artist: "Artist".into(),
        album: None,
        album_artist: None,
        track_no: None,
        disc_no: None,
        year: None,
        genre: None,
        duration_ms: 1000,
        size_bytes: 1000,
        format: None,
        bitrate_kbps: None,
        archived_path: None,
    })
    .unwrap();
    db.upsert_holding("alpha", "phone", &hash, None).unwrap();
    db.missing_on_device("alpha", "phone", 10).unwrap();

    // A playlist, from its first song to its removal.
    let playlist = db
        .create_playlist("alpha", "Mix", None, PlaylistVisibility::Friends)
        .unwrap();
    let add = PlaylistEdit::Add {
        track: NewPlaylistItem {
            title: format!("Song {turn}"),
            artist: "Artist".into(),
            album: None,
            duration_ms: None,
            artwork_url: None,
            origin_uri: None,
        },
        after_item_id: None,
    };
    db.apply_playlist_edits(&playlist.id, "alpha", playlist.revision, &[add])
        .unwrap();
    db.list_user_playlists("alpha").unwrap();
    db.get_playlist_items(&playlist.id).unwrap();
    db.delete_playlist(&playlist.id, "alpha").unwrap();

    // A jam, from opening the room to closing it.
    let jam = db.create_jam("alpha", JamMode::Democracy).unwrap();
    db.join_jam(&jam.id, "bravo").unwrap();
    let (song, _) = db
        .add_jam_track(
            &jam.id,
            "alpha",
            "uri",
            "Song",
            "Artist",
            None,
            1000,
            false,
            JamMode::Democracy,
            None,
            None,
        )
        .unwrap();
    db.approve_jam_track(&jam.id, &song, "bravo").unwrap();
    db.jam_for_member("bravo").unwrap().unwrap();
    db.friend_jams("bravo").unwrap();
    db.end_jam(&jam.id).unwrap();
}

/// SQLite asks the authorizer about each thing a statement touches while it compiles it, and never
/// while it runs it. So a call that was made before must not wake it at all.
#[test]
fn a_statement_is_compiled_once() {
    let (db, token) = two_friends();
    let compiled = Log::default();
    let log = compiled.clone();
    db.conn
        .lock()
        .unwrap()
        .authorizer(Some(move |asked: AuthContext<'_>| {
            // `BEGIN` and `COMMIT` are the library's own, and cost nothing to compile.
            if !matches!(asked.action, AuthAction::Transaction { .. }) {
                log.lock().unwrap().push(format!("{:?}", asked.action));
            }
            Authorization::Allow
        }))
        .unwrap();

    everyday_calls(&db, &token, 1);
    assert!(!compiled.lock().unwrap().is_empty());
    compiled.lock().unwrap().clear();

    everyday_calls(&db, &token, 2);
    let again = compiled.lock().unwrap();
    assert!(again.is_empty(), "compiled a second time: {again:#?}");
}

/// Names are matched whatever their case, and an index only serves a comparison that uses its own
/// collation. Without one each of these read every friendship, or every account, on the server.
#[test]
fn looking_someone_up_reads_only_their_rows() {
    let (db, _) = two_friends();
    let ran = Log::default();
    let log = ran.clone();
    db.conn
        .lock()
        .unwrap()
        .trace_v2(
            TraceEventCodes::SQLITE_TRACE_STMT,
            Some(move |event: TraceEvent<'_>| {
                if let TraceEvent::Stmt(statement, _) = event {
                    log.lock().unwrap().push(statement.sql().into_owned());
                }
            }),
        )
        .unwrap();

    db.account("ALPHA").unwrap().unwrap();
    db.profile("alpha").unwrap().unwrap();
    assert!(db.are_friends("Alpha", "BRAVO").unwrap());
    assert_eq!(db.friends("ALPHA").unwrap().len(), 1);
    db.incoming_requests("alpha").unwrap();
    db.outgoing_requests("alpha").unwrap();
    db.friend_jams("alpha").unwrap();

    let conn = db.conn.lock().unwrap();
    let ran: BTreeSet<String> = ran.lock().unwrap().drain(..).collect();
    assert!(!ran.is_empty());
    for sql in ran {
        let mut plan = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        let values = vec![rusqlite::types::Null; plan.parameter_count()];
        let steps: Vec<String> = plan
            .query_map(rusqlite::params_from_iter(values), |row| row.get(3))
            .unwrap()
            .collect::<Result<_>>()
            .unwrap();
        for table in ["users", "friendships", "f", "mine"] {
            let scan = format!("SCAN {table}");
            assert!(
                !steps
                    .iter()
                    .any(|step| *step == scan || step.starts_with(&format!("{scan} "))),
                "reads all of `{table}`: {steps:#?}\n{sql}"
            );
        }
    }
}
