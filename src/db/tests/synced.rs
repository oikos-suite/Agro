//! What each device last told the server, and what all of them share.

use crate::db::vault::VaultLabel;
use crate::db::*;
use crate::playlists::visibility::PlaylistVisibility;

fn heard(db: &Db, who: &str, device: &str, title: &str) {
    db.update_handoff(
        who, "t", title, "A", None, None, 0, 1000, true, device, None, None, None, None, None,
    )
    .unwrap();
}

#[test]
fn a_device_is_known_by_what_it_told_for_its_own_account() {
    let db = Db::new_in_memory().unwrap();
    // The same id for two accounts: each client picks its own.
    for who in ["alpha", "beta"] {
        for device in ["phone", "laptop"] {
            db.upsert_node(device, who, NodeName::Set(device), "wanda", None, None)
                .unwrap();
        }
    }
    heard(&db, "alpha", "phone", "Slow Tide");
    heard(&db, "beta", "phone", "Another Song");
    db.upsert_holding("alpha", "phone", "hash-1", None).unwrap();
    db.upsert_holding("alpha", "phone", "hash-2", None).unwrap();
    db.upsert_holding("beta", "laptop", "hash-1", None).unwrap();
    let label = VaultLabel {
        device_id: "phone".into(),
        device_name: None,
        app_version: None,
        format: 1,
        plain_bytes: 1,
        sections: vec![],
    };
    let backup = db.store_vault_backup("alpha", &label, b"sealed").unwrap();

    // The laptop was named last, so it spoke last.
    let [laptop, phone] = &db.synced_devices("alpha").unwrap()[..] else {
        panic!("one row for each device of the account");
    };
    assert_eq!((laptop.device_id.as_str(), laptop.tracks), ("laptop", 0));
    assert!(laptop.last_heard.is_none() && laptop.last_backup_at.is_none());
    assert_eq!((phone.device_id.as_str(), phone.tracks), ("phone", 2));
    assert_eq!(phone.last_heard.as_ref().unwrap().track_title, "Slow Tide");
    assert_eq!(phone.last_backup_at, Some(backup.created_at));
}

#[test]
fn what_is_shared_is_counted_for_the_account_alone() {
    let db = Db::new_in_memory().unwrap();
    db.create_playlist("alpha", "Mornings", None, PlaylistVisibility::Private)
        .unwrap();
    let playlists = db.synced_playlists("alpha").unwrap();
    assert_eq!((playlists.count, playlists.at.is_some()), (1, true));
    let theirs = db.synced_playlists("beta").unwrap();
    assert_eq!((theirs.count, theirs.at), (0, None));
    let plays = db.synced_plays("alpha").unwrap();
    assert_eq!((plays.count, plays.at), (0, None));
}
