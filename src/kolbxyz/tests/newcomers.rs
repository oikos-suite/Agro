//! Someone new here is let in with nothing left to ask, if this server takes anybody.

use super::*;

const CREATE: &str = "/api/v1/kolbxyz/create";
const START: &str = "/api/v1/kolbxyz/start";

/// A server where everyone from before has brought their things over.
async fn server_all_claimed(newcomers: Option<AccountState>) -> Server {
    let server = server_that_takes(newcomers).await;
    server.linked("alpha");
    server.linked("beta");
    server
}

#[tokio::test]
async fn someone_new_is_asked_nothing() {
    let server = server_all_claimed(Some(AccountState::Active)).await;
    let who = server.account.knows("Zoë9");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let step = browser.step().await;
    assert_eq!(
        (&step["step"], &step["name"]),
        (&json!("ready"), &json!("Zoë9"))
    );
    assert!(server.lets_in(&browser.token().await).await);

    let account = server.db.account("zoe9").unwrap().unwrap();
    assert_eq!(account.role, Role::Member);
    assert_eq!(account.trust, crate::db::identity::Trust::New);
    let shown = server.db.profile("zoe9").unwrap().unwrap();
    assert_eq!(shown.display_name.as_deref(), Some("Zoë9"));
}

/// The question exists because only they can tell: a name is no proof of anything.
#[tokio::test]
async fn while_something_is_unclaimed_they_are_asked_whether_it_is_theirs() {
    let server = server().await;
    let who = server.account.knows("Beta");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let step = browser.step().await;
    assert_eq!(step["step"], "first-time");
    assert_eq!(step["signupsOpen"], true);
    assert!(
        server.db.account_for_kolbxyz(&who).unwrap().is_none(),
        "they were given an account before they answered"
    );

    let (status, step) = browser.post(CREATE, json!({})).await;
    assert_eq!(status, StatusCode::OK, "{step}");
    assert_eq!(step["step"], "ready");
    let theirs = server.db.account_for_kolbxyz(&who).unwrap().unwrap();
    assert_ne!(theirs.username, "beta");
    assert!(
        server.db.kolbxyz_link("beta").unwrap().is_none(),
        "a kolbxyz name alone gave away what beta has here"
    );
    assert_eq!(
        refused(&browser.post(CREATE, json!({})).await),
        "already_linked",
        "one person was given two accounts"
    );
}

#[tokio::test]
async fn someone_new_waits_for_approval_where_the_operator_asks_for_it() {
    let server = server_all_claimed(Some(AccountState::Pending)).await;
    let who = server.account.knows("Gamma");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let step = browser.step().await;
    assert_eq!(
        (&step["step"], &step["reason"]),
        (&json!("blocked"), &json!("pending"))
    );
}

#[tokio::test]
async fn a_server_that_takes_nobody_new_says_so() {
    let server = server_all_claimed(None).await;
    let who = server.account.knows("Gamma");
    let mut browser = server.browser();
    assert_eq!(
        browser.arrive(START, &who, NOW).await,
        "/#kolbxyzError=closed"
    );
    assert_eq!(
        server.account.open_sign_ins(),
        0,
        "it left a session behind"
    );
    assert!(server.db.account("gamma").unwrap().is_none());
}

/// Whoever was here before still gets in, so the question is asked and one answer is missing.
#[tokio::test]
async fn a_server_that_takes_nobody_new_still_asks_who_was_here_before() {
    let server = server_that_takes(None).await;
    let who = server.account.knows("Gamma");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    assert_eq!(browser.step().await["signupsOpen"], false);
    assert_eq!(refused(&browser.post(CREATE, json!({})).await), "closed");
}

/// The other two ways to get an account would each be a way round the kolbxyz limits.
#[tokio::test]
async fn an_account_is_only_ever_made_through_kolbxyz() {
    let server = server().await;
    let (status, _) = server
        .browser()
        .post("/api/v1/signup", json!({"username": "gamma"}))
        .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(server.db.account("gamma").unwrap().is_none());
}

async fn server_that_takes(newcomers: Option<AccountState>) -> Server {
    server_with(|config| config.newcomers = newcomers).await
}

/// The first account administers the server, and is made with the setup token its operator has.
#[tokio::test]
async fn the_first_account_of_a_server_is_not_made_this_way() {
    let server = server().await;
    for name in ["alpha", "beta"] {
        server.db.delete_user(name).unwrap();
    }
    let who = server.account.knows("Gamma");
    assert_eq!(
        server.browser().arrive(START, &who, NOW).await,
        "/#kolbxyzError=closed"
    );
}
