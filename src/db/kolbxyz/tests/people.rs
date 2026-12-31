//! One account: whoever has a kolbxyz one is that person here, with its name and its picture.

use super::*;
use crate::db::social::Profile;

fn shown(profile: &Profile) -> (&str, Option<&str>) {
    (
        profile.display_name.as_deref().unwrap_or_default(),
        profile.avatar_url.as_deref(),
    )
}

#[test]
fn a_person_is_shown_as_their_kolbxyz_account_shows_them() {
    let db = db();
    db.update_profile(
        "beta",
        Some("Old name"),
        Some("Hello"),
        Some("https://old/pic"),
    )
    .unwrap();
    db.set_discoverable("beta", true).unwrap();
    let kolb = person("p1", "Kolb");
    db.link_kolbxyz("beta", &kolb).unwrap();
    let theirs = ("Kolb", kolb.picture.as_deref());

    let profile = db.profile("beta").unwrap().unwrap();
    assert_eq!(shown(&profile), theirs);
    assert_eq!(profile.bio.as_deref(), Some("Hello"), "the rest is Agro's");
    let found = db.search_users("alpha", "kol", 20).unwrap();
    assert_eq!(found.iter().map(shown).collect::<Vec<_>>(), [theirs]);
    assert!(db.search_users("alpha", "old", 20).unwrap().is_empty());

    db.send_friend_request("beta", "alpha").unwrap();
    let asking = db.incoming_requests("alpha").unwrap();
    assert_eq!(shown(&asking[0].profile), theirs);
    db.accept_friend_request("alpha", "beta").unwrap();
    assert_eq!(shown(&db.friends("alpha").unwrap()[0]), theirs);

    // Whoever has no kolbxyz account yet is shown as before.
    assert_eq!(shown(&db.friends("beta").unwrap()[0]), ("", None));
}

#[test]
fn a_new_person_starts_at_the_lowest_level_with_nothing_to_choose() {
    let db = db();
    let account = db
        .create_kolbxyz_account(AccountState::Active, &person("p3", "Gamma"))
        .unwrap();
    assert_eq!(account.username, "gamma");
    assert_eq!(account.trust, Trust::New);
    assert_eq!(account.role, Role::Member);
    assert!(!db.has_usable_passphrase("gamma").unwrap());
    let known = db.account_for_kolbxyz("p3").unwrap().unwrap();
    assert_eq!(known.username, "gamma");
    assert_eq!(db.account("beta").unwrap().unwrap().trust, Trust::Trusted);

    let again = db.create_kolbxyz_account(AccountState::Active, &person("p3", "Gamma"));
    assert_eq!(again.unwrap_err(), LinkRefused::PersonTaken);
    assert_eq!(db.user_count().unwrap(), 3, "one person was given two");
}

/// Everything here is filed under a short key in plain letters. A kolbxyz name may be one already
/// in use, or hold letters such a key cannot, and neither is the person's problem.
#[test]
fn whatever_someone_is_called_there_is_a_key_to_file_them_under() {
    let db = db();
    for (subject, name, key) in [
        ("p3", "Beta", "beta-2"),
        ("p4", "BÊTA", "beta-3"),
        ("p5", "Zoë9", "zoe9"),
        ("p6", "Łuł", "u"),
        ("p7", "ßøæ", "someone"),
        ("p8", "øøø", "someone-2"),
    ] {
        let account = db
            .create_kolbxyz_account(AccountState::Active, &person(subject, name))
            .unwrap();
        assert_eq!(account.username, key);
        let shown = db.profile(key).unwrap().unwrap().display_name;
        assert_eq!(shown.as_deref(), Some(name));
        assert_eq!(crate::login::normalise_username(key).as_deref(), Some(key));
    }
    assert!(db.kolbxyz_link("beta").unwrap().is_none());
}

#[test]
fn what_is_unclaimed_is_what_somebody_could_still_claim() {
    let db = db();
    assert!(db.has_unclaimed_accounts().unwrap());
    db.link_kolbxyz("alpha", &person("p1", "Kolb")).unwrap();
    assert!(db.has_unclaimed_accounts().unwrap());
    // Past the date it opens nothing, and can still be claimed.
    db.set_kolbxyz_link_by(Some(1)).unwrap();
    assert!(db.has_unclaimed_accounts().unwrap());
    db.set_account_state("beta", AccountState::Suspended)
        .unwrap();
    assert!(
        !db.has_unclaimed_accounts().unwrap(),
        "closed by the administrator"
    );
    db.set_account_state("beta", AccountState::Active).unwrap();
    db.link_kolbxyz("beta", &person("p2", "Beta")).unwrap();
    assert!(!db.has_unclaimed_accounts().unwrap());

    // Someone who deleted their kolbxyz account and made another has their passphrase to say so.
    db.set_kolbxyz_standing("p2", Standing::Deleted).unwrap();
    assert!(db.has_unclaimed_accounts().unwrap());
    db.mark_passphrase_unusable("beta").unwrap();
    assert!(
        !db.has_unclaimed_accounts().unwrap(),
        "and without one, nothing"
    );
}
