//! What the database makes of a link: who is let in, for how long, and what ends with what.

use super::*;
use crate::db::identity::{AccountState, Role, Trust};
use crate::db::social::FriendState;

fn person(subject: &str, name: &str) -> Person {
    Person::for_tests(subject, name)
}

/// `alpha` administers, `beta` is a member; both predate the link.
fn db() -> Db {
    let db = Db::new_in_memory().unwrap();
    db.create_account("alpha", "alpha-pass", Role::Admin, AccountState::Active)
        .unwrap();
    db.create_account("beta", "beta-pass", Role::Member, AccountState::Active)
        .unwrap();
    db
}

fn state_of(db: &Db, username: &str) -> AccountState {
    db.account(username).unwrap().unwrap().state
}

fn is_let_in(db: &Db, token: &str) -> bool {
    let by_request = db
        .account_for_token(token)
        .unwrap()
        .is_some_and(|(account, _)| account.state.is_active());
    let by_socket = db
        .token_is_live(&crate::credentials::hash_token(token))
        .unwrap();
    assert_eq!(by_request, by_socket, "requests and sockets disagree");
    by_request
}

/// A device signed in through kolbxyz, and the sign-in it came from.
fn signed_in(db: &Db, username: &str) -> (String, String) {
    let token = db
        .open_kolbxyz_session(username, "Chrome", "sealed", None)
        .unwrap();
    let session = db
        .read()
        .query_row(
            "SELECT kolbxyz_session FROM app_passwords WHERE token = ?1",
            [crate::credentials::hash_token(&token)],
            |row| row.get(0),
        )
        .unwrap();
    (token, session)
}

mod asking;
mod devices;
mod friends;
mod people;

#[test]
fn a_person_is_one_account_and_an_account_one_person() {
    let db = db();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    assert_eq!(
        db.account_for_kolbxyz("p1").unwrap().unwrap().username,
        "beta"
    );
    assert!(db.account_for_kolbxyz("p2").unwrap().is_none());

    assert_eq!(
        db.link_kolbxyz("alpha", &person("p1", "Kolb")),
        Err(LinkRefused::PersonTaken)
    );
    assert_eq!(
        db.link_kolbxyz("beta", &person("p2", "Other")),
        Err(LinkRefused::AccountTaken)
    );
    assert_eq!(
        db.account_for_kolbxyz("p1").unwrap().unwrap().username,
        "beta",
        "a refused link moved the one there was"
    );
}

/// The administrator's own suspension and the kolbxyz one are two answers. Lifting one must not
/// lift the other.
#[test]
fn a_suspension_from_kolbxyz_closes_the_account_until_it_is_lifted() {
    let db = db();
    let old_device = db.mint_device_token("beta", "phone").unwrap();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    let (browser, _) = signed_in(&db, "beta");
    assert!(is_let_in(&db, &old_device) && is_let_in(&db, &browser));

    db.set_kolbxyz_standing("p1", Standing::Suspended { until: None })
        .unwrap();
    assert_eq!(state_of(&db, "beta"), AccountState::Suspended);
    assert!(!is_let_in(&db, &old_device) && !is_let_in(&db, &browser));

    db.set_account_state("beta", AccountState::Active).unwrap();
    assert_eq!(
        state_of(&db, "beta"),
        AccountState::Suspended,
        "approving in Agro lifted what kolbxyz had suspended"
    );

    db.set_kolbxyz_standing("p1", Standing::Active).unwrap();
    assert!(is_let_in(&db, &old_device) && is_let_in(&db, &browser));

    db.set_account_state("beta", AccountState::Suspended)
        .unwrap();
    db.set_kolbxyz_standing("p1", Standing::Active).unwrap();
    assert!(
        !is_let_in(&db, &browser),
        "kolbxyz lifted Agro's own suspension"
    );
}

/// Friends, search and profiles leave out whoever is suspended, whoever suspended them.
#[test]
fn someone_suspended_by_kolbxyz_is_not_shown_to_others() {
    let db = db();
    db.send_friend_request("alpha", "beta").unwrap();
    db.accept_friend_request("beta", "alpha").unwrap();
    db.link_kolbxyz("beta", &person("p1", "Kolb")).unwrap();
    assert_eq!(db.friends("alpha").unwrap().len(), 1);
    assert!(db.profile("beta").unwrap().is_some());

    db.set_kolbxyz_standing("p1", Standing::Suspended { until: None })
        .unwrap();
    assert!(db.friends("alpha").unwrap().is_empty());
    assert!(db.profile("beta").unwrap().is_none());
}

#[test]
fn after_the_closing_date_only_linked_accounts_are_let_in() {
    let db = db();
    let alpha = db.mint_device_token("alpha", "laptop").unwrap();
    let beta = db.mint_device_token("beta", "phone").unwrap();
    db.link_kolbxyz("alpha", &person("p1", "Kolb")).unwrap();
    let now = chrono::Utc::now().timestamp();

    db.set_kolbxyz_link_by(Some(now + 60)).unwrap();
    assert!(is_let_in(&db, &alpha) && is_let_in(&db, &beta));

    db.set_kolbxyz_link_by(Some(now - 60)).unwrap();
    assert!(is_let_in(&db, &alpha));
    assert!(!is_let_in(&db, &beta));
    assert_eq!(state_of(&db, "beta"), AccountState::Unlinked);

    // Nothing was thrown away: the same device comes back once the account is linked.
    db.link_kolbxyz("beta", &person("p2", "Beta")).unwrap();
    assert!(is_let_in(&db, &beta));
}

#[test]
fn without_a_closing_date_nobody_has_to_link() {
    let db = db();
    let beta = db.mint_device_token("beta", "phone").unwrap();
    db.set_kolbxyz_link_by(Some(1)).unwrap();
    db.set_kolbxyz_link_by(None).unwrap();
    assert!(is_let_in(&db, &beta));
}

/// Linking looks past what kolbxyz holds and never past what the administrator decided.
#[test]
fn only_an_account_the_administrator_lets_in_may_be_linked() {
    let db = db();
    db.set_kolbxyz_link_by(Some(1)).unwrap();
    assert!(
        db.may_link_kolbxyz("beta").unwrap(),
        "the date is what linking is for"
    );
    db.set_account_state("beta", AccountState::Suspended)
        .unwrap();
    assert!(!db.may_link_kolbxyz("beta").unwrap());
    db.set_account_state("beta", AccountState::Pending).unwrap();
    assert!(!db.may_link_kolbxyz("beta").unwrap());
    assert!(!db.may_link_kolbxyz("nobody").unwrap());
}
