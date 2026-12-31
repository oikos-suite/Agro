//! Whom to ask the kolbxyz account about, and what its answers change.

use super::*;

#[test]
fn whom_to_ask_about_again() {
    let db = db();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    let (_, session) = signed_in(&db, "beta");
    let now = chrono::Utc::now().timestamp();
    let people = |db: &Db, now| db.kolbxyz_people_to_ask(now, 10).unwrap();
    let sessions = |db: &Db, now| -> Vec<String> {
        let due = db.kolbxyz_sessions_to_ask(now, 10).unwrap();
        due.into_iter().map(|s| s.id).collect()
    };
    let nobody = |db: &Db, now| people(db, now).is_empty() && sessions(db, now).is_empty();

    // Asked about at once: whatever happened between the sign-in and this row went unheard.
    assert_eq!(people(&db, now), vec!["p1".to_string()]);
    assert_eq!(sessions(&db, now), vec![session.clone()]);
    db.set_kolbxyz_standing("p1", Standing::Active).unwrap();
    db.kolbxyz_session_stands(&session).unwrap();
    assert!(nobody(&db, now));

    db.kolbxyz_changed(&["p1".into(), "stranger".into()], "cursor-2")
        .unwrap();
    assert_eq!(people(&db, now), vec!["p1".to_string()]);
    assert_eq!(sessions(&db, now), vec![session.clone()]);
    assert_eq!(db.kolbxyz_cursor().unwrap().as_deref(), Some("cursor-2"));

    db.set_kolbxyz_standing("p1", Standing::Active).unwrap();
    db.kolbxyz_session_stands(&session).unwrap();
    assert!(nobody(&db, now));

    // Each sign-in is asked about once a day, or it would lapse from disuse over there.
    assert_eq!(sessions(&db, now + 25 * 3600), vec![session]);

    // A suspension that ends by itself is announced by nobody.
    let until = Some(now + 100);
    db.set_kolbxyz_standing("p1", Standing::Suspended { until })
        .unwrap();
    assert!(people(&db, now + 99).is_empty());
    assert_eq!(people(&db, now + 101), vec!["p1".to_string()]);

    db.kolbxyz_ask_about_everyone("cursor-3").unwrap();
    assert_eq!(people(&db, now), vec!["p1".to_string()]);
}

#[test]
fn a_deleted_person_is_erased_after_the_delay_and_may_come_back_before() {
    let db = db();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    db.set_kolbxyz_standing("p1", Standing::Deleted).unwrap();
    // Said twice, it must not start the delay again.
    let now = chrono::Utc::now().timestamp();
    db.set_kolbxyz_standing("p1", Standing::Deleted).unwrap();
    assert!(db.kolbxyz_deleted_before(now - 60).unwrap().is_empty());
    assert_eq!(
        db.kolbxyz_deleted_before(now + 60).unwrap(),
        vec!["beta".to_string()]
    );

    // A new kolbxyz account, and the passphrase of the old Agro one.
    db.link_kolbxyz("beta", &person("p9", "Again")).unwrap();
    assert!(db.kolbxyz_deleted_before(now + 60).unwrap().is_empty());
    assert!(state_of(&db, "beta").is_active());
    assert!(db.account_for_kolbxyz("p1").unwrap().is_none());
}

/// Coming back is proof enough to be let in now, and not a reason to stop asking.
#[test]
fn whoever_signs_in_again_is_active_and_asked_about() {
    let db = db();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    assert!(db.set_kolbxyz_standing("p1", Standing::Unknown).unwrap());
    assert!(
        !db.set_kolbxyz_standing("p1", Standing::Unknown).unwrap(),
        "the same answer twice is not a change"
    );

    db.kolbxyz_arrived(&person("p1", "Renamed")).unwrap();
    assert!(state_of(&db, "beta").is_active());
    assert_eq!(db.kolbxyz_link("beta").unwrap().unwrap().name, "Renamed");
    assert_eq!(
        db.kolbxyz_people_to_ask(0, 10).unwrap(),
        vec!["p1".to_string()]
    );
}
