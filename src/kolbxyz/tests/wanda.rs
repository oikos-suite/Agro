//! Wanda signs in through the browser and gets a token of its own, never through an address.

use super::*;
use sha2::{Digest, Sha256};

const VERIFIER: &str = "a-verifier-only-this-copy-of-wanda-ever-knew";
const ANSWER: &str = "/api/v1/kolbxyz/wanda/answer";
const TRADE: &str = "/api/v1/kolbxyz/wanda/token";

fn from_wanda() -> String {
    let challenge = crate::oidc::base64url(&Sha256::digest(VERIFIER));
    format!("/api/v1/kolbxyz/wanda?challenge={challenge}&state=its-state&device=Pixel%209")
}

/// What the address that opens Wanda carries.
fn carried(answer: &Value) -> HashMap<String, String> {
    let to = answer["to"].as_str().unwrap();
    let url = reqwest::Url::parse(to).unwrap();
    assert!(to.starts_with("wanda://agro?"), "{to}");
    url.query_pairs().into_owned().collect()
}

#[tokio::test]
async fn wanda_is_connected_once_its_owner_says_so() {
    let server = server().await;
    let who = server.linked("beta");
    server
        .db
        .enrol_vault_key("beta", "its-salt", "its-sealed-key")
        .unwrap();
    let mut browser = server.browser();
    browser.arrive(&from_wanda(), &who, NOW).await;
    let step = browser.step().await;
    assert_eq!(step["step"], "connect-wanda");
    assert_eq!(step["device"], "Pixel 9");
    let session = browser.post("/api/v1/kolbxyz/session", json!({})).await;
    assert_eq!(
        refused(&session),
        "start_again",
        "the page took what is Wanda's"
    );

    let (_, answer) = browser.post(ANSWER, json!({"allow": true})).await;
    let carried = carried(&answer);
    assert_eq!(carried["state"], "its-state");

    // Another app on the phone may see that address. Without the verifier it is worth nothing.
    let trade = json!({"code": carried["code"], "verifier": VERIFIER});
    let (status, body) = server.browser().post(TRADE, trade.clone()).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["username"], "beta");
    assert_eq!(body["vaultSalt"], "its-salt");
    assert_eq!(body["vaultKeyWrapped"], "its-sealed-key");
    assert!(server.lets_in(body["token"].as_str().unwrap()).await);
    assert_eq!(
        server.db.list_app_passwords("beta").unwrap()[0].label,
        "Pixel 9"
    );

    let again = server.browser().post(TRADE, trade).await;
    assert_eq!(refused(&again), "start_again");
}

#[tokio::test]
async fn a_code_without_its_verifier_is_worth_nothing_and_is_used_up() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();
    browser.arrive(&from_wanda(), &who, NOW).await;
    let (_, answer) = browser.post(ANSWER, json!({"allow": true})).await;
    let code = &carried(&answer)["code"];
    for verifier in ["another-verifier-that-somebody-made-up-just-now", VERIFIER] {
        let trade = json!({"code": code, "verifier": verifier});
        let answer = server.browser().post(TRADE, trade).await;
        assert_eq!(refused(&answer), "start_again");
    }
    assert!(server.db.list_app_passwords("beta").unwrap().is_empty());
}

#[tokio::test]
async fn saying_no_sends_wanda_away_with_nothing() {
    let server = server().await;
    let who = server.linked("beta");
    let mut browser = server.browser();
    browser.arrive(&from_wanda(), &who, NOW).await;
    let (_, answer) = browser.post(ANSWER, json!({"allow": false})).await;
    let carried = carried(&answer);
    assert_eq!(carried["error"], "cancelled");
    assert_eq!(carried["state"], "its-state");
    assert!(!carried.contains_key("code"));
    assert_eq!(
        server.account.open_sign_ins(),
        0,
        "it left a session behind"
    );
}

/// Nobody has to go and make an account in a browser first.
#[tokio::test]
async fn someone_new_gets_their_account_on_the_way() {
    let server = server().await;
    let who = server.account.knows("Gamma");
    let mut browser = server.browser();
    browser.arrive(&from_wanda(), &who, NOW).await;
    assert_eq!(browser.step().await["step"], "first-time");
    assert_eq!(
        refused(&browser.post(ANSWER, json!({"allow": true})).await),
        "start_again",
        "Wanda was let in before there was an account"
    );
    let (_, step) = browser.post("/api/v1/kolbxyz/create", json!({})).await;
    assert_eq!(step["step"], "connect-wanda");
}

#[tokio::test]
async fn someone_new_is_only_asked_about_wanda_once_everything_is_claimed() {
    let server = server().await;
    server.linked("alpha");
    server.linked("beta");
    let who = server.account.knows("Gamma");
    let mut browser = server.browser();
    browser.arrive(&from_wanda(), &who, NOW).await;
    assert_eq!(browser.step().await["step"], "connect-wanda");
}

#[tokio::test]
async fn what_wanda_sends_has_to_look_right() {
    let server = server().await;
    let mut browser = server.browser();
    for start in [
        "/api/v1/kolbxyz/wanda",
        "/api/v1/kolbxyz/wanda?challenge=short&state=its-state",
        &from_wanda().replace("state=its-state", "state="),
        &from_wanda().replace("its-state", &"s".repeat(200)),
    ] {
        assert_eq!(browser.follow(start).await, "/#kolbxyzError=start_again");
    }
}
