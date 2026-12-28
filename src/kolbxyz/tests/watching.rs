//! What happens over there reaches people here, and what only looks like it does not.

use super::fake::Stands;
use super::*;

/// `beta`, linked and signed in with a browser, next to a phone from before the link.
async fn two_devices(server: &Server) -> (String, String, String) {
    let who = server.linked("beta");
    let phone = server.db.mint_device_token("beta", "phone").unwrap();
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let token = browser.token().await;
    server.tick().await.unwrap();
    assert!(server.lets_in(&token).await && server.lets_in(&phone).await);
    (who, token, phone)
}

#[tokio::test]
async fn a_suspension_over_there_closes_every_device_here_until_it_ends() {
    let server = server().await;
    let (who, browser, phone) = two_devices(&server).await;

    server.account.now_stands(&who, Stands::Suspended(None));
    let mut told = server.state.ws_hub.credential_changes.subscribe();
    server.tick().await.unwrap();
    assert!(!server.lets_in(&browser).await && !server.lets_in(&phone).await);
    assert!(told.has_changed().unwrap(), "open sockets were not told");

    server.account.now_stands(&who, Stands::Fine);
    server.tick().await.unwrap();
    assert!(server.lets_in(&browser).await && server.lets_in(&phone).await);
    told.mark_unchanged();
    server.tick().await.unwrap();
    assert!(!told.has_changed().unwrap(), "nothing changed");
}

/// Nobody announces the end of a suspension that ends by itself.
#[tokio::test]
async fn a_suspension_with_an_end_is_asked_about_again_when_it_comes() {
    let server = server().await;
    let (who, browser, _) = two_devices(&server).await;
    let past = chrono::Utc::now().timestamp_millis() - 5000;
    server
        .account
        .now_stands(&who, Stands::Suspended(Some(past)));
    server.tick().await.unwrap();
    assert!(!server.lets_in(&browser).await);
    server.account.changes_silently(&who, Stands::Fine);
    server.tick().await.unwrap();
    assert!(server.lets_in(&browser).await);
}

#[tokio::test]
async fn signing_out_over_there_ends_what_came_from_it() {
    let server = server().await;
    let (who, browser, phone) = two_devices(&server).await;
    server.account.signs_out_everywhere(&who);
    server.tick().await.unwrap();
    assert!(!server.lets_in(&browser).await);
    assert!(server.lets_in(&phone).await, "it did not come from kolbxyz");
}

/// A device added from one that signed in with kolbxyz goes with it. It would otherwise be a way to
/// stay after being signed out everywhere.
#[tokio::test]
async fn a_device_added_from_a_sign_in_ends_with_it() {
    for add in [
        r#"mutation { it: createAppPassword(userId: "beta", label: "tv") { token } }"#,
        r#"mutation { it: pairDevice(userId: "beta", label: "tv") { token } }"#,
    ] {
        let server = server().await;
        let (who, browser, _) = two_devices(&server).await;
        let request = client().post(format!("{}/graphql", server.url));
        let request = request.bearer_auth(&browser).json(&json!({"query": add}));
        let answer: Value = request.send().await.unwrap().json().await.unwrap();
        let added = answer["data"]["it"]["token"].as_str().unwrap();
        assert!(server.lets_in(added).await);

        server.account.signs_out_everywhere(&who);
        server.tick().await.unwrap();
        assert!(!server.lets_in(added).await, "{add}");
    }
}

/// And the other way round, however the device here was let go.
#[tokio::test]
async fn signing_out_here_ends_the_sign_in_over_there() {
    let server = server().await;
    let (_, browser, _) = two_devices(&server).await;
    assert_eq!(server.account.open_sign_ins(), 1);
    server.tick().await.unwrap();
    assert_eq!(server.account.open_sign_ins(), 1, "it is still in use");

    let hash = crate::credentials::hash_token(&browser);
    server.db.revoke_token(&hash).unwrap();
    server.tick().await.unwrap();
    assert_eq!(server.account.open_sign_ins(), 0);
}

#[tokio::test]
async fn an_account_service_that_is_down_signs_nobody_out() {
    let server = server().await;
    let (who, browser, _) = two_devices(&server).await;
    server.account.is_down(true);
    server.account.now_stands(&who, Stands::Suspended(None));
    assert!(server.tick().await.is_err());
    assert!(server.lets_in(&browser).await);

    server.account.is_down(false);
    server.tick().await.unwrap();
    assert!(
        !server.lets_in(&browser).await,
        "what it missed was not caught up"
    );
}

/// It may have gone back to an older copy of its database, and cannot say what changed.
#[tokio::test]
async fn everyone_is_asked_about_when_changes_were_missed() {
    let server = server().await;
    let (who, browser, _) = two_devices(&server).await;
    server.account.changes_silently(&who, Stands::Unheard);
    server.tick().await.unwrap();
    assert!(server.lets_in(&browser).await);
    server.account.lost_track();
    server.tick().await.unwrap();
    assert!(!server.lets_in(&browser).await);
    assert!(server.db.account("beta").unwrap().is_some());

    // Signing in again is all it takes: they are the same person over there.
    let mut again = server.browser();
    server.account.changes_silently(&who, Stands::Fine);
    again.sign_in_as(&who).await;
    assert_eq!(again.step().await["account"], "beta");
}

#[tokio::test]
async fn a_deleted_person_is_kept_out_at_once_and_erased_after_a_month() {
    let server = server().await;
    let (who, browser, _) = two_devices(&server).await;
    let admin = server.linked("alpha");
    server.account.now_stands(&who, Stands::Deleted);
    server.account.now_stands(&admin, Stands::Deleted);
    server.tick().await.unwrap();
    assert!(!server.lets_in(&browser).await);
    assert!(server.db.account("beta").unwrap().is_some());

    let month_ago = chrono::Utc::now().timestamp() - 31 * 24 * 3600;
    server
        .db
        .conn
        .lock()
        .unwrap()
        .execute("UPDATE kolbxyz_links SET standing_since = ?1", [month_ago])
        .unwrap();
    server.tick().await.unwrap();
    assert!(server.db.account("beta").unwrap().is_none());
    assert!(
        server.db.account("alpha").unwrap().is_some(),
        "the server was left without its administrator"
    );
}

/// Counted from the first answer, because nobody can link an account before there is one.
#[tokio::test]
async fn the_closing_date_starts_when_the_account_first_answers() {
    let server = server().await;
    server.account.is_down(true);
    assert!(server.tick().await.is_err());
    assert_eq!(server.db.kolbxyz_link_by().unwrap(), None);

    server.account.is_down(false);
    server.tick().await.unwrap();
    let left = server.db.kolbxyz_link_by().unwrap().unwrap() - chrono::Utc::now().timestamp();
    assert!((60 * 86400 - 5..=60 * 86400).contains(&left), "{left}");
    server.tick().await.unwrap();
    let still = server.db.kolbxyz_link_by().unwrap().unwrap() - chrono::Utc::now().timestamp();
    assert!(still <= left, "every contact pushed the date back");
}

#[tokio::test]
async fn a_new_name_or_a_new_look_over_there_is_soon_the_one_shown_here() {
    let server = server().await;
    let (who, ..) = two_devices(&server).await;
    server.account.renames(&who, "Beta the Second");
    server.account.becomes(&who, "penguin");
    server.tick().await.unwrap();
    let seen = server.db.kolbxyz_look("beta").unwrap().unwrap();
    assert_eq!(seen.username, "Beta the Second");
    assert_eq!(
        (seen.look.animal.as_str(), seen.look.planet.as_str()),
        ("penguin", "lavender")
    );
    assert!(seen.picture.unwrap().ends_with("a-penguin.webp"));
}
