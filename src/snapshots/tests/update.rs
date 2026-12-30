//! The copy made before the schema changes, and the refusal without it.

use super::*;
use crate::snapshots::copy::check_room;
use crate::snapshots::open_database;

#[test]
fn an_old_database_is_copied_before_it_is_updated() {
    let home = Home::with_old_database();
    let db = open_database(&home.database(), &home.config()).unwrap();
    assert!(db.account("alpha").unwrap().is_some());
    drop(db);

    assert_eq!(version_of(&home.database()), schema_version());
    let copies = home.copies(Kind::BeforeUpdate);
    assert_eq!(copies.len(), 1);
    assert_eq!(copies[0].version, OLD);
    assert_eq!(version_of(&copies[0].path), OLD);
}

/// The way back, as the README gives it, and then forward again.
#[test]
fn a_restored_copy_opens_and_updates() {
    let home = Home::with_old_database();
    let db = open_database(&home.database(), &home.config()).unwrap();
    add_account(&db, "beta");
    drop(db);

    for sidecar in ["agro_data.db-wal", "agro_data.db-shm"] {
        let _ = std::fs::remove_file(home.0.join(sidecar));
    }
    let copy = home.copies(Kind::BeforeUpdate).remove(0);
    std::fs::copy(&copy.path, home.database()).unwrap();
    assert_eq!(version_of(&home.database()), OLD);

    let db = open_database(&home.database(), &home.config()).unwrap();
    assert!(db.account("alpha").unwrap().is_some());
    assert!(db.account("beta").unwrap().is_none());
    assert_eq!(version_of(&home.database()), schema_version());
}

#[test]
fn without_a_copy_there_is_no_update() {
    let home = Home::with_old_database();
    // A file where the folder should be, which not even root can write a copy into.
    std::fs::write(home.config().dir, "").unwrap();

    let refused = open_database(&home.database(), &home.config())
        .err()
        .unwrap();
    let said = format!("{refused:?}");
    assert!(said.contains("Agro did not start"), "{said}");
    assert!(said.contains(home.config().dir.to_str().unwrap()), "{said}");
    assert!(said.contains("AGRO_SKIP_UPDATE_COPY=1"), "{said}");
    assert_eq!(version_of(&home.database()), OLD);

    let config = Config {
        skip_before_update: true,
        ..home.config()
    };
    open_database(&home.database(), &config).unwrap();
    assert_eq!(version_of(&home.database()), schema_version());
}

#[test]
fn a_full_disk_is_no_place_for_a_copy() {
    let mb = 1024 * 1024;
    assert!(check_room(200 * mb, Some(300 * mb)).is_ok());
    assert!(check_room(200 * mb, None).is_ok());
    let said = check_room(200 * mb, Some(210 * mb))
        .unwrap_err()
        .to_string();
    assert_eq!(said, "it needs 264 MB free and the disk has 210 MB");
}

#[test]
fn nothing_to_lose_nothing_to_copy() {
    let fresh = Home::new();
    drop(open_database(&fresh.database(), &fresh.config()).unwrap());
    assert!(fresh.files().is_empty());

    let nobody_in_it = Home::new();
    old_database(&nobody_in_it.database(), OLD as usize);
    drop(open_database(&nobody_in_it.database(), &nobody_in_it.config()).unwrap());
    assert!(nobody_in_it.files().is_empty());

    let up_to_date = Home::with_old_database();
    drop(Db::new(up_to_date.database()).unwrap());
    drop(open_database(&up_to_date.database(), &up_to_date.config()).unwrap());
    assert!(up_to_date.files().is_empty());
}

/// Under systemd a server that cannot start is started again every five seconds.
#[test]
fn an_update_that_keeps_failing_does_not_keep_copying() {
    let home = Home::with_old_database();
    // One of the later migrations makes a table by this name, and stops at finding it there.
    home.sql("CREATE TABLE handoff_state_v2 (id INTEGER)");
    let attempt = || {
        assert!(open_database(&home.database(), &home.config()).is_err());
        home.files()
    };
    attempt();
    let stopped_at = version_of(&home.database());
    assert!(stopped_at > OLD);

    let after_two = attempt();
    assert_eq!(attempt(), after_two);
    assert_eq!(attempt(), after_two);
    // The one that matters is still there: the last database the older version could use.
    let versions: Vec<_> = home.copies(Kind::BeforeUpdate);
    assert!(versions.iter().any(|copy| copy.version == OLD));
    assert_eq!(versions.len(), 2);
}
