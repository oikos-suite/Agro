//! What a device that came from kolbxyz may do, and what ends it.

use super::*;

/// Signing out of kolbxyz ends what came from that sign-in, a device paired from it included, and
/// nothing else.
#[test]
fn a_sign_in_that_ends_takes_its_own_devices_with_it() {
    let db = db();
    let old_device = db.mint_device_token("beta", "phone").unwrap();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    let (browser, session) = signed_in(&db, "beta");
    let paired = db
        .mint_device_token_from(
            "beta",
            "terminal",
            &crate::credentials::hash_token(&browser),
        )
        .unwrap();
    let (elsewhere, _) = signed_in(&db, "beta");

    assert_eq!(db.end_kolbxyz_session(&session).unwrap(), 2);
    assert!(db.account_for_token(&browser).unwrap().is_none());
    assert!(db.account_for_token(&paired).unwrap().is_none());
    assert!(is_let_in(&db, &old_device) && is_let_in(&db, &elsewhere));
}

/// However a device was let go, the sign-in behind it is one to close at kolbxyz too.
#[test]
fn a_sign_in_with_no_device_left_is_one_to_close() {
    let db = db();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    let (browser, session) = signed_in(&db, "beta");
    let paired = db
        .mint_device_token_from("beta", "tui", &crate::credentials::hash_token(&browser))
        .unwrap();
    let spare = crate::credentials::hash_token(&paired);
    assert!(db.unused_kolbxyz_sessions().unwrap().is_empty());

    db.revoke_all_tokens("beta", Some(&spare)).unwrap();
    assert!(
        db.unused_kolbxyz_sessions().unwrap().is_empty(),
        "the terminal still depends on it"
    );
    db.revoke_all_tokens("beta", None).unwrap();
    let left: Vec<String> = db
        .unused_kolbxyz_sessions()
        .unwrap()
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(left, vec![session]);
}

#[test]
fn something_grave_needs_a_passkey_used_a_moment_ago() {
    let db = db();
    let now = chrono::Utc::now().timestamp();
    let old = db.mint_device_token("alpha", "laptop").unwrap();
    let hash = |token: &str| crate::credentials::hash_token(token);
    assert!(
        !db.kolbxyz_must_confirm("alpha", &hash(&old)).unwrap(),
        "an account that is not linked has no passkey to use"
    );

    db.link_kolbxyz("alpha", &person("p1", "Kolb")).unwrap();
    assert!(
        !db.kolbxyz_must_confirm("alpha", &hash(&old)).unwrap(),
        "with the delegation off there is nowhere to confirm"
    );
    db.set_kolbxyz_on(true).unwrap();
    assert!(db.kolbxyz_must_confirm("alpha", &hash(&old)).unwrap());

    let signed_in = |proved_until| {
        db.open_kolbxyz_session("alpha", "Chrome", "sealed", Some(proved_until))
            .unwrap()
    };
    let fresh = signed_in(now + 300);
    assert!(!db.kolbxyz_must_confirm("alpha", &hash(&fresh)).unwrap());
    let stale = signed_in(now - 1);
    assert!(db.kolbxyz_must_confirm("alpha", &hash(&stale)).unwrap());

    assert!(db
        .kolbxyz_proved("alpha", &hash(&stale), now + 300)
        .unwrap());
    assert!(!db.kolbxyz_must_confirm("alpha", &hash(&stale)).unwrap());
    assert!(
        !db.kolbxyz_proved("beta", &hash(&stale), now + 300).unwrap(),
        "somebody else's passkey counted for this device"
    );
}

/// For someone who lost their kolbxyz account: the way back to the passphrase.
#[test]
fn an_unlinked_account_keeps_its_old_devices_and_loses_the_ones_from_kolbxyz() {
    let db = db();
    let old_device = db.mint_device_token("beta", "phone").unwrap();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    let (browser, session) = signed_in(&db, "beta");
    assert!(!db.unlink_kolbxyz("alpha").unwrap());

    assert!(db.unlink_kolbxyz("beta").unwrap());
    assert!(db.kolbxyz_link("beta").unwrap().is_none());
    assert!(is_let_in(&db, &old_device));
    assert!(db.account_for_token(&browser).unwrap().is_none());
    assert_eq!(db.unused_kolbxyz_sessions().unwrap()[0].id, session);
}

/// `agro admin-link`, for when kolbxyz cannot be asked or no longer knows the administrator.
#[test]
fn a_rescue_session_lets_the_administrator_past_kolbxyz_for_an_hour() {
    let db = db();
    db.link_kolbxyz("alpha", &person("p1", "Kolb")).unwrap();
    db.set_kolbxyz_on(true).unwrap();
    db.set_kolbxyz_standing("p1", Standing::Deleted).unwrap();
    let ordinary = db.mint_device_token("alpha", "laptop").unwrap();
    assert!(!is_let_in(&db, &ordinary));

    let rescue = db.mint_rescue_token("alpha").unwrap().unwrap();
    assert!(is_let_in(&db, &rescue));
    let hash = crate::credentials::hash_token(&rescue);
    assert!(!db.kolbxyz_must_confirm("alpha", &hash).unwrap());
    let expires: String = db
        .read()
        .query_row(
            "SELECT expires_at FROM app_passwords WHERE token = ?1",
            [&hash],
            |row| row.get(0),
        )
        .unwrap();
    let expires = chrono::DateTime::parse_from_rfc3339(&expires).unwrap();
    let left = expires.with_timezone(&chrono::Utc) - chrono::Utc::now();
    assert!((3590..=3600).contains(&left.num_seconds()), "{left}");

    assert!(
        db.mint_rescue_token("beta").unwrap().is_none(),
        "a member was given an administrator's way in"
    );
    db.set_account_state("alpha", AccountState::Suspended)
        .unwrap();
    assert!(
        !is_let_in(&db, &rescue),
        "it also passed Agro's own decision"
    );
}
