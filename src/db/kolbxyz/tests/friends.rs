//! The copy kept here of who is whose friend at the kolbxyz account.

use super::*;

/// `beta` and `zoe` have a kolbxyz account that keeps friends, `alpha` has none.
fn db_with_friends() -> Db {
    let db = db();
    db.create_account("zoe", "zoe-pass", Role::Member, AccountState::Active)
        .unwrap();
    for (name, subject) in [("beta", "p-beta"), ("zoe", "p-zoe")] {
        db.link_kolbxyz(name, &person(subject, name)).unwrap();
    }
    db.set_kolbxyz_on(true).unwrap();
    db.set_kolbxyz_keeps_friends(true).unwrap();
    db
}

fn friends_with(who: &str) -> Friends {
    Friends {
        friends: vec![who.into()],
        ..Friends::default()
    }
}

fn befriend(db: &Db, one: &str, two: &str) {
    assert!(db.send_friend_request(one, two).unwrap());
    assert!(db.accept_friend_request(two, one).unwrap());
}

#[test]
fn what_the_account_says_of_one_person_is_said_of_both() {
    let db = db_with_friends();
    let news = db
        .apply_kolbxyz_friends("p-beta", &friends_with("p-zoe"))
        .unwrap();
    assert_eq!(news.len(), 1);
    assert!(db.are_friends("beta", "zoe").unwrap());
    // Said again, and from the other side, it is not news.
    for (of, with) in [("p-beta", "p-zoe"), ("p-zoe", "p-beta")] {
        let news = db.apply_kolbxyz_friends(of, &friends_with(with)).unwrap();
        assert_eq!(news, []);
    }
    let news = db
        .apply_kolbxyz_friends("p-zoe", &Friends::default())
        .unwrap();
    assert!(matches!(news[..], [FriendNews::Apart { .. }]));
    assert_eq!(db.friend_state("beta", "zoe").unwrap(), None);
}

/// Ids this server never met are the account's business, and never this server's to guess at.
#[test]
fn people_who_are_not_here_are_passed_over() {
    let db = db_with_friends();
    for subject in ["p-beta", "p-nobody"] {
        let news = db.apply_kolbxyz_friends(subject, &friends_with("p-elsewhere"));
        assert_eq!(news.unwrap(), []);
    }
    let own = db.apply_kolbxyz_friends("p-beta", &friends_with("p-beta"));
    assert_eq!(own.unwrap(), []);
}

/// A person's lists say nothing of who blocked them, so they cannot be what ends a block.
#[test]
fn a_block_ends_only_with_the_word_of_whoever_made_it() {
    let db = db_with_friends();
    let blocks = Friends {
        blocked: vec!["p-beta".into()],
        ..Friends::default()
    };
    db.apply_kolbxyz_friends("p-zoe", &blocks).unwrap();
    db.apply_kolbxyz_friends("p-beta", &Friends::default())
        .unwrap();
    let state = |db: &Db| db.friend_state("beta", "zoe").unwrap();
    assert_eq!(state(&db), Some(FriendState::Blocked));
    db.apply_kolbxyz_friends("p-zoe", &Friends::default())
        .unwrap();
    assert_eq!(state(&db), None);
}

/// A request made in another service is shown to whoever was asked, and to nobody else.
#[test]
fn only_the_lists_of_whoever_asked_say_that_they_asked_here() {
    let db = db_with_friends();
    let asked = Friends {
        asked: vec!["p-beta".into()],
        ..Friends::default()
    };
    let asking = Friends {
        asking: vec!["p-zoe".into()],
        ..Friends::default()
    };
    let elsewhere = |news: &[FriendNews]| match news {
        [FriendNews::Asked { elsewhere, .. }] => *elsewhere,
        other => panic!("{other:?}"),
    };
    let news = db.apply_kolbxyz_friends("p-zoe", &asked).unwrap();
    assert!(elsewhere(&news));
    // Whoever asked has nothing in their own lists, which does not take the request back.
    let news = db.apply_kolbxyz_friends("p-beta", &Friends::default());
    assert_eq!(news.unwrap(), []);
    assert_eq!(db.incoming_requests("zoe").unwrap().len(), 1);
    assert!(db.outgoing_requests("beta").unwrap().is_empty());
    assert_eq!(db.friend_state("beta", "zoe").unwrap(), None);

    // Once they ask here as well it is theirs to see, and the same request.
    let news = db.apply_kolbxyz_friends("p-beta", &asking).unwrap();
    assert_eq!(news, []);
    assert_eq!(db.outgoing_requests("beta").unwrap().len(), 1);
    // As it is however late the lists of whoever was asked are heard.
    assert_eq!(db.apply_kolbxyz_friends("p-zoe", &asked).unwrap(), []);
    assert_eq!(db.outgoing_requests("beta").unwrap().len(), 1);

    // Turned down there: only who saw it is told, and nothing is left of it.
    let news = db.apply_kolbxyz_friends("p-zoe", &Friends::default());
    assert!(matches!(&news.unwrap()[..], [FriendNews::Apart { told }] if told.len() == 2));
    db.apply_kolbxyz_friends("p-zoe", &asked).unwrap();
    let news = db.apply_kolbxyz_friends("p-zoe", &Friends::default());
    assert_eq!(
        news.unwrap(),
        [FriendNews::Apart {
            told: vec!["zoe".into()]
        }]
    );
}

/// Like everything else of theirs: it goes when they are erased, and is there if they come back.
#[test]
fn the_friends_of_somebody_who_deleted_their_account_wait_with_the_rest() {
    let db = db_with_friends();
    db.apply_kolbxyz_friends("p-beta", &friends_with("p-zoe"))
        .unwrap();
    db.set_kolbxyz_standing("p-zoe", Standing::Deleted).unwrap();
    db.apply_kolbxyz_friends("p-beta", &Friends::default())
        .unwrap();
    assert!(db.are_friends("beta", "zoe").unwrap());
    assert_eq!(db.kolbxyz_pair("beta", "zoe").unwrap(), None);
    assert!(db.friends_to_hand_over(None, 9).unwrap().is_empty());

    // The new account they come back with has never heard of their friends.
    db.link_kolbxyz("zoe", &person("p-again", "Zoe")).unwrap();
    let waits = db.friends_to_hand_over(None, 9).unwrap();
    assert_eq!(waits.len(), 1, "{waits:?}");
    // Until it has, that it does not know them is no reason to end anything.
    db.apply_kolbxyz_friends("p-again", &Friends::default())
        .unwrap();
    assert!(db.are_friends("beta", "zoe").unwrap());
    db.friend_handed_over(&waits[0]).unwrap();
    assert!(db.friends_to_hand_over(None, 9).unwrap().is_empty());
}

#[test]
fn only_what_is_between_two_people_with_an_account_is_handed_over() {
    let db = db_with_friends();
    befriend(&db, "beta", "alpha");
    assert_eq!(db.kolbxyz_pair("beta", "alpha").unwrap(), None);
    assert!(db.friends_to_hand_over(None, 9).unwrap().is_empty());

    befriend(&db, "zoe", "beta");
    let waits = db.friends_to_hand_over(None, 9).unwrap();
    assert_eq!(waits.len(), 1, "a friendship is one thing to say");
    assert_eq!(waits[0].state, FriendState::Accepted);
    // With when it was accepted, not when it was asked.
    db.read()
        .execute_batch("UPDATE friendships SET created_at = '2025-02-01T00:00:00+00:00' WHERE user_id = 'zoe'; UPDATE friendships SET created_at = '2025-02-03T00:00:00+00:00' WHERE user_id = 'beta' AND friend_id = 'zoe';")
        .unwrap();
    let since = db.friends_to_hand_over(None, 9).unwrap()[0].since;
    assert_eq!(since, Some(1_738_540_800_000));
    let between = db.friends_to_hand_over(Some(("Zoe", "BETA")), 9).unwrap();
    assert_eq!(between.len(), 1);
    assert!(db
        .friends_to_hand_over(Some(("beta", "alpha")), 9)
        .unwrap()
        .is_empty());
}

/// The operator turned it off, and may turn it on again with another kolbxyz account behind it.
#[test]
fn a_server_that_stops_asking_the_account_keeps_the_friends() {
    let db = db_with_friends();
    db.apply_kolbxyz_friends("p-beta", &friends_with("p-zoe"))
        .unwrap();
    db.set_kolbxyz_on(false).unwrap();
    assert!(!db.kolbxyz_keeps_friends().unwrap());
    assert_eq!(db.kolbxyz_pair("beta", "zoe").unwrap(), None);
    assert!(db.are_friends("beta", "zoe").unwrap());
    assert_eq!(db.friends_to_hand_over(None, 9).unwrap().len(), 1);
}
