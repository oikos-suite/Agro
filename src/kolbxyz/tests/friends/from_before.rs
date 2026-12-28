//! Friends made here before the kolbxyz account kept any, or before one of them had an account.

use super::*;

/// `alpha` and `beta`, friends here, with whichever of them has a kolbxyz account by now.
async fn friends_from_before(linked: &[&str]) -> Server {
    let server = server().await;
    assert!(server.db.send_friend_request("beta", "alpha").unwrap());
    assert!(server.db.accept_friend_request("alpha", "beta").unwrap());
    for who in linked {
        server.linked(who);
    }
    server
}

#[tokio::test]
async fn they_come_along() {
    let server = friends_from_before(&["alpha", "beta"]).await;
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "beta//");
    assert_eq!(server.account.friends_of("p-alpha"), "p-beta///");
    let since = server.account.were_friends_since().unwrap();
    assert!((0..60_000).contains(&(chrono::Utc::now().timestamp_millis() - since)));
    // It is nothing new to either of them.
    assert_eq!(server.told("alpha").len() + server.told("beta").len(), 0);

    // From then on it is the account's, and no longer handed over again once it has ended there.
    server.account.does("p-alpha", "remove", "p-beta");
    server.tick().await.unwrap();
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "//");
    assert_eq!(server.account.friends_of("p-alpha"), "///");
}

#[tokio::test]
async fn so_do_requests_and_blocks() {
    let server = server().await;
    assert!(server.db.send_friend_request("beta", "alpha").unwrap());
    let (alpha, beta) = (server.linked("alpha"), server.linked("beta"));
    server.tick().await.unwrap();
    assert_eq!(server.account.friends_of(&alpha), format!("/{beta}//"));

    let server = super::super::server().await;
    assert!(server.db.block_user("beta", "alpha").unwrap());
    let (alpha, beta) = (server.linked("alpha"), server.linked("beta"));
    server.tick().await.unwrap();
    assert_eq!(server.account.friends_of(&beta), format!("///{alpha}"));
}

/// Somebody may have blocked the other over there since: that is the later word.
#[tokio::test]
async fn a_block_over_there_ends_a_friendship_from_here() {
    let server = friends_from_before(&["alpha", "beta"]).await;
    server.account.does("p-alpha", "block", "p-beta");
    server.tick().await.unwrap();
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("beta"), "//");
    assert_eq!(server.account.friends_of("p-alpha"), "///p-beta");
}

/// What somebody does before the server has got round to handing over comes after it all the same.
#[tokio::test]
async fn ending_one_before_it_was_handed_over_ends_it() {
    let server = friends_from_before(&["alpha", "beta"]).await;
    server.db.set_kolbxyz_keeps_friends(true).unwrap();
    server.does("alpha", "removeFriend", "beta").await;
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("beta"), "//");
    assert_eq!(server.account.friends_of("p-beta"), "///");
}

#[tokio::test]
async fn with_somebody_who_has_no_kolbxyz_account_they_stay_here() {
    let server = friends_from_before(&["alpha"]).await;
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "beta//");
    assert_eq!(server.account.friends_of("p-alpha"), "///");
    // And go on working, whatever becomes of the kolbxyz account.
    server.account.is_down(true);
    let done = server.does("alpha", "removeFriend", "beta").await;
    assert_eq!(done, json!(true));
    let sent = server.does("beta", "sendFriendRequest", "alpha").await;
    assert_eq!(sent, json!(false), "alpha chose not to be found");
    server.db.set_discoverable("alpha", true).unwrap();
    let sent = server.does("beta", "sendFriendRequest", "alpha").await;
    assert_eq!(sent, json!(true));
    server.does("alpha", "acceptFriendRequest", "beta").await;
    server.account.is_down(false);

    // Until they have one.
    server.linked("beta");
    server.tick().await.unwrap();
    assert_eq!(server.account.friends_of("p-alpha"), "p-beta///");
    assert_eq!(server.friends_of("alpha"), "beta//");
}

/// Either service may be brought up to date first.
#[tokio::test]
async fn an_older_kolbxyz_account_is_told_nothing_until_it_keeps_friends() {
    let server = friends_from_before(&["alpha", "beta"]).await;
    server.account.has_never_heard_of_friends(true);
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "beta//");
    let done = server.does("alpha", "removeFriend", "beta").await;
    assert_eq!(done, json!(true));
    server.db.send_friend_request("beta", "alpha").unwrap();
    server.db.accept_friend_request("alpha", "beta").unwrap();
    assert_eq!(server.account.friends_of("p-alpha"), "///");

    server.account.has_never_heard_of_friends(false);
    server.tick().await.unwrap();
    assert_eq!(server.account.friends_of("p-alpha"), "p-beta///");
    assert_eq!(server.friends_of("alpha"), "beta//");
}

/// Somebody new finds here the friends they already have elsewhere, if those are here too.
#[tokio::test]
async fn somebody_new_already_has_their_friends() {
    let server = server().await;
    let alpha = server.linked("alpha");
    server.linked("beta");
    let zoe = server.account.knows("Zoe");
    server.account.does(&zoe, "befriend", &alpha);
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("alpha"), "//");

    let mut browser = server.browser();
    browser.sign_in_as(&zoe).await;
    browser.token().await;
    server.tick().await.unwrap();
    assert_eq!(server.friends_of("zoe"), "alpha//");
    assert_eq!(server.friends_of("alpha"), "zoe//");
}
