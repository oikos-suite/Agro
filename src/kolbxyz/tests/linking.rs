//! Someone who was here before ties their account to their kolbxyz one, once.

use super::*;

fn old(username: &str) -> Value {
    json!({"username": username, "passphrase": PASSPHRASE})
}

const LINK: &str = "/api/v1/kolbxyz/link";

#[tokio::test]
async fn the_passphrase_links_an_account_one_last_time() {
    let server = server().await;
    let who = server.account.knows("Kolb");
    let phone = server.db.mint_device_token("beta", "phone").unwrap();
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let step = browser.step().await;
    assert_eq!(step["step"], "first-time");
    assert_eq!(step["name"], "Kolb");
    assert_eq!(step["canLink"], true);

    let wrong = json!({"username": "beta", "passphrase": "not-this-one"});
    let (status, _) = browser.post(LINK, wrong).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(browser.step().await["step"], "first-time");

    let (status, step) = browser.post(LINK, old(" Beta ")).await;
    assert_eq!(status, StatusCode::OK, "{step}");
    assert_eq!(
        (&step["step"], &step["account"]),
        (&json!("ready"), &json!("beta"))
    );
    assert!(server.lets_in(&browser.token().await).await);
    assert!(
        server.lets_in(&phone).await,
        "their other devices were cut off"
    );

    // The passphrase has done its job. It opens the encrypted backups and nothing else.
    let (status, body) = server.passphrase_sign_in("beta").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "SIGN_IN_WITH_KOLBXYZ");
    assert_eq!(server.passphrase_sign_in("alpha").await.0, StatusCode::OK);
}

/// What someone who found a recovery code looks like. It opens their own things over there, and
/// must not be what takes over an account here.
#[tokio::test]
async fn the_recovery_code_does_not_link() {
    let server = server().await;
    let who = server.account.knows("Kolb");
    let mut browser = server.browser();
    let recovered = fake::SignsIn {
        recovered: true,
        ..NOW
    };
    browser
        .arrive("/api/v1/kolbxyz/start", &who, recovered)
        .await;
    assert_eq!(browser.step().await["canLink"], false);
    assert_eq!(
        refused(&browser.post(LINK, old("beta")).await),
        "not_proved"
    );
    assert!(server.db.kolbxyz_link("beta").unwrap().is_none());
}

#[tokio::test]
async fn an_account_that_is_somebody_s_is_not_given_to_another() {
    let server = server().await;
    server.linked("beta");
    let other = server.account.knows("Other");
    let mut browser = server.browser();
    browser.sign_in_as(&other).await;
    assert_eq!(
        refused(&browser.post(LINK, old("beta")).await),
        "already_linked"
    );
}

/// The one person nobody else can speak for: whoever has no sign-in in progress.
#[tokio::test]
async fn nothing_is_linked_without_having_arrived() {
    let server = server().await;
    let answer = server.browser().post(LINK, old("beta")).await;
    assert_eq!(refused(&answer), "start_again");
}

/// Whoever already has an account here is signed in to it, not asked to take a second.
#[tokio::test]
async fn a_person_who_is_linked_is_not_linked_again() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    assert_eq!(
        refused(&browser.post(LINK, old("alpha")).await),
        "already_linked"
    );
}

#[tokio::test]
async fn after_the_closing_date_linking_is_all_the_passphrase_is_good_for() {
    let server = server().await;
    let phone = server.db.mint_device_token("beta", "phone").unwrap();
    server.db.set_kolbxyz_link_by(Some(1)).unwrap();
    let (status, body) = server.passphrase_sign_in("beta").await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["code"], "LINK_FIRST");
    assert!(!server.lets_in(&phone).await);
    let request = client().post(format!("{}/graphql", server.url));
    let (status, body) = server.browser().send(request.bearer_auth(&phone)).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert_eq!(body["errors"][0]["extensions"]["code"], "LINK_FIRST");

    let who = server.account.knows("Kolb");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let (status, step) = browser.post(LINK, old("beta")).await;
    assert_eq!(status, StatusCode::OK, "{step}");
    assert!(server.lets_in(&phone).await);
}

#[tokio::test]
async fn an_account_the_administrator_closed_is_not_opened_by_linking() {
    let server = server().await;
    server
        .db
        .set_account_state("beta", AccountState::Suspended)
        .unwrap();
    let who = server.account.knows("Kolb");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let (status, _) = browser.post(LINK, old("beta")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert!(server.db.kolbxyz_link("beta").unwrap().is_none());
}

/// A stolen passphrase does not become a way round the second factor by being used here.
#[tokio::test]
async fn an_account_with_a_second_factor_is_asked_for_it() {
    let server = server().await;
    {
        let _env = crate::totp::tests::with_key();
        let enrolment = server.db.begin_totp_enrolment("beta").unwrap();
        let now = chrono::Utc::now().timestamp() as u64;
        let code = crate::totp::generate_at(&enrolment.secret_base32, now - 30).unwrap();
        server
            .db
            .confirm_totp_enrolment("beta", &code, None)
            .unwrap();
    }
    let who = server.account.knows("Kolb");
    let mut browser = server.browser();
    browser.sign_in_as(&who).await;
    let (status, body) = browser.post(LINK, old("beta")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body["totpRequired"], true);
    assert!(server.db.kolbxyz_link("beta").unwrap().is_none());
}

/// For an account from before that never had a passphrase, made through single sign-on.
#[tokio::test]
async fn an_account_with_no_passphrase_links_from_a_device_that_is_in() {
    let server = server().await;
    let who = server.account.knows("Kolb");
    let device = server.db.mint_device_token("beta", "laptop").unwrap();
    let mut browser = server.browser();
    browser.device = Some(device);
    assert_eq!(
        browser.follow(LINK).await,
        "/#kolbxyzError=not_proved",
        "a device alone is not enough where there is a passphrase to ask for"
    );
    server.db.mark_passphrase_unusable("beta").unwrap();
    let recovered = fake::SignsIn {
        recovered: true,
        ..NOW
    };
    let with_the_code = browser.arrive(LINK, &who, recovered).await;
    assert_eq!(with_the_code, "/#kolbxyzError=not_proved");
    assert!(server.db.kolbxyz_link("beta").unwrap().is_none());

    assert_eq!(browser.arrive(LINK, &who, NOW).await, "/#linked");
    assert_eq!(
        server.db.kolbxyz_link("beta").unwrap().unwrap().name,
        "Kolb"
    );
    assert_eq!(
        server.account.open_sign_ins(),
        0,
        "it left a session behind"
    );
}

/// An address can come from anyone, so it never says whose account is being tied or proved.
#[tokio::test]
async fn an_address_does_not_say_whose_account_it_is() {
    let server = server().await;
    let device = server.db.mint_device_token("beta", "laptop").unwrap();
    server.db.mark_passphrase_unusable("beta").unwrap();
    let mut browser = server.browser();
    for path in [LINK, "/api/v1/kolbxyz/confirm", "/api/v1/oidc/link"] {
        let answer = browser.open(&format!("{path}?token={device}")).await;
        assert_eq!(answer.status(), StatusCode::UNAUTHORIZED, "{path}");
        assert!(answer.headers().get("set-cookie").is_none(), "{path}");
    }

    // Whoever is signed in here goes on as themselves, whatever the address says.
    let own = server.db.mint_device_token("alpha", "desktop").unwrap();
    browser.device = Some(own);
    assert_eq!(
        browser.follow(&format!("{LINK}?token={device}")).await,
        "/#kolbxyzError=not_proved",
        "alpha has a passphrase to do it with"
    );
}
