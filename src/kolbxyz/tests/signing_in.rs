//! Someone whose account here is linked signs in, and nobody else does it for them.

use super::*;

#[tokio::test]
async fn a_server_that_keeps_its_own_accounts_offers_none_of_this() {
    let mut server = server().await;
    let plain = crate::login::tests::test_state(server.db.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    server.url = format!("http://{}", listener.local_addr().unwrap());
    let schema = crate::app_schema::build(&plain, plain.setup_token.clone());
    let app =
        crate::routes::build(plain, schema).into_make_service_with_connect_info::<SocketAddr>();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });

    let mut browser = server.browser();
    let config = browser.get("/api/v1/kolbxyz/config").await;
    assert_eq!(config, (StatusCode::OK, json!({"enabled": false})));
    let sent_to = browser.follow("/api/v1/kolbxyz/start").await;
    assert_eq!(sent_to, "/#kolbxyzError=off");
    let arrival = browser.get("/api/v1/kolbxyz/arrival").await;
    assert_eq!(arrival.0, StatusCode::NOT_FOUND);
    assert_eq!(server.passphrase_sign_in("beta").await.0, StatusCode::OK);
}

#[tokio::test]
async fn a_linked_person_is_signed_in_to_their_account() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();
    let config = browser.get("/api/v1/kolbxyz/config").await.1;
    assert_eq!(
        config,
        json!({"enabled": true, "account": server.account.url})
    );

    browser.sign_in_as(&who).await;
    let step = browser.step().await;
    assert_eq!(step["step"], "ready");
    assert_eq!(step["account"], "beta");

    let (status, body) = browser.post("/api/v1/kolbxyz/session", json!({})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["username"], "beta");
    assert_eq!(body["role"], "member");
    assert!(body.get("vaultSalt").is_some() && body.get("vaultKeyWrapped").is_some());
    assert!(server.lets_in(body["token"].as_str().unwrap()).await);

    // Once: what is left in the browser opens nothing more.
    let again = browser.post("/api/v1/kolbxyz/session", json!({})).await;
    assert_eq!(refused(&again), "start_again");
}

/// The device list names the browser, here and at the kolbxyz account.
#[tokio::test]
async fn the_device_keeps_the_name_it_gave() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();
    let long = "x".repeat(60);
    for (given, kept) in [
        ("Chrome%20on%20Linux", "Chrome on Linux".to_string()),
        (long.as_str(), "x".repeat(40)),
        ("%0A", "Browser".to_string()),
    ] {
        let start = format!("/api/v1/kolbxyz/start?device={given}");
        browser.arrive(&start, &who, NOW).await;
        browser.token().await;
        let labels: Vec<String> = server
            .db
            .list_app_passwords("beta")
            .unwrap()
            .into_iter()
            .map(|device| device.label)
            .collect();
        assert!(labels.contains(&kept), "{labels:?}");
    }
}

/// Someone starts a sign-in as themselves and sends the last address to somebody else.
#[tokio::test]
async fn only_the_browser_that_left_can_come_back() {
    let server = server().await;
    let who = server.linked("beta");
    let mut one = server.browser();
    let away = one.follow("/api/v1/kolbxyz/start").await;
    let back = server.account.says_yes(&away, &who, NOW);

    let mut other = server.browser();
    assert_eq!(other.follow(&back).await, "/#kolbxyzError=start_again");
    other.follow("/api/v1/kolbxyz/start").await;
    assert_eq!(other.follow(&back).await, "/#kolbxyzError=start_again");
    assert_eq!(
        refused(&other.get("/api/v1/kolbxyz/arrival").await),
        "start_again"
    );
    assert_eq!(server.account.open_sign_ins(), 0);
}

#[tokio::test]
async fn an_address_that_was_used_is_used_up() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();
    let away = browser.follow("/api/v1/kolbxyz/start").await;
    let back = server.account.says_yes(&away, &who, NOW);
    assert_eq!(browser.follow(&back).await, "/#kolbxyz");
    assert_eq!(browser.follow(&back).await, "/#kolbxyzError=start_again");
}

#[tokio::test]
async fn a_refusal_over_there_is_told_in_the_page() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();

    let away = browser.follow("/api/v1/kolbxyz/start").await;
    let back = server.account.says_no(&away);
    assert_eq!(browser.follow(&back).await, "/#kolbxyzError=cancelled");

    let away = browser.follow("/api/v1/kolbxyz/start").await;
    let back = server.account.says_yes(&away, &who, NOW);
    server
        .account
        .now_stands(&who, fake::Stands::Suspended(None));
    assert_eq!(browser.follow(&back).await, "/#kolbxyzError=suspended");

    let away = browser.follow("/api/v1/kolbxyz/start").await;
    let back = server.account.says_yes(&away, &who, NOW);
    server.account.is_down(true);
    assert_eq!(browser.follow(&back).await, "/#kolbxyzError=away");
}

/// kolbxyz says who someone is. Whether they may come in is still this server's to say.
#[tokio::test]
async fn an_account_suspended_here_stays_out() {
    let server = server().await;
    let who = server.linked("beta");
    server
        .db
        .set_account_state("beta", AccountState::Suspended)
        .unwrap();
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let step = browser.step().await;
    assert_eq!(
        (&step["step"], &step["reason"]),
        (&json!("blocked"), &json!("suspended"))
    );
    let session = browser.post("/api/v1/kolbxyz/session", json!({})).await;
    assert_eq!(refused(&session), "not_active");
}

#[tokio::test]
async fn one_address_cannot_ask_for_ever() {
    let server = server().await;
    let mut browser = server.browser();
    let mut sent_to = String::new();
    for _ in 0..=TRIES {
        sent_to = browser.follow("/api/v1/kolbxyz/start").await;
    }
    assert_eq!(sent_to, "/#kolbxyzError=too_many");
}

/// A passkey is two factors already, and the code would go with a passphrase that opens nothing.
#[tokio::test]
async fn an_administrator_who_is_linked_owes_no_authenticator_code() {
    let server = server().await;
    assert!(!crate::auth::has_second_factor(&server.state, "alpha"));
    server.linked("alpha");
    assert!(crate::auth::has_second_factor(&server.state, "alpha"));
}
