//! What an administrator does to others needs the passkey itself, used a moment ago.

use super::*;

const CONFIRM: &str = "/api/v1/kolbxyz/confirm";

async fn graphql(server: &Server, token: &str, query: &str) -> Value {
    client()
        .post(format!("{}/graphql", server.url))
        .bearer_auth(token)
        .json(&json!({ "query": query }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

/// The code of the refusal, or nothing when it went through.
fn code(answer: &Value) -> Option<&str> {
    match &answer["errors"] {
        Value::Null => None,
        errors => Some(
            errors[0]["extensions"]["code"]
                .as_str()
                .unwrap_or("something else"),
        ),
    }
}

const GRAVE: [&str; 5] = [
    r#"mutation { setAccountState(username: "beta", state: "suspended") { state } }"#,
    r#"mutation { setAccountQuota(username: "beta", quotaBytes: 5) { quotaBytes } }"#,
    r#"mutation { setCanArchive(username: "beta", canArchive: true) { canArchive } }"#,
    r#"mutation { setAccountTrust(username: "beta", trust: "new") { trust } }"#,
    r#"mutation { deleteAccount(username: "beta") }"#,
];

#[tokio::test]
async fn a_token_that_was_stolen_cannot_administer_anyone() {
    let server = server().await;
    let who = server.linked("alpha");
    let mut browser = server.browser();
    let hour_ago = fake::SignsIn {
        seconds_ago: 3600,
        ..NOW
    };
    browser
        .arrive("/api/v1/kolbxyz/start", &who, hour_ago)
        .await;
    let token = browser.token().await;
    for grave in GRAVE {
        let answer = graphql(&server, &token, grave).await;
        assert_eq!(code(&answer), Some("CONFIRM_FIRST"), "{grave}");
    }
    assert!(server.db.account("beta").unwrap().is_some());

    let confirm = format!("{CONFIRM}?token={token}");
    let away = browser.follow(&confirm).await;
    assert!(away.contains("&fresh=1"), "{away}");
    assert_eq!(browser.arrive(&confirm, &who, NOW).await, "/#confirmed");
    assert_eq!(
        server.account.open_sign_ins(),
        1,
        "it left a session behind"
    );
    for grave in GRAVE {
        let answer = graphql(&server, &token, grave).await;
        assert_eq!(code(&answer), None, "{grave}: {answer}");
    }
}

/// `fresh=1` is in an address anyone can change, so what comes back is what counts.
#[tokio::test]
async fn an_old_sign_in_the_recovery_code_or_somebody_else_prove_nothing() {
    let server = server().await;
    let who = server.linked("alpha");
    let other = server.linked("beta");
    let token = server.db.mint_device_token("alpha", "laptop").unwrap();
    let confirm = format!("{CONFIRM}?token={token}");
    let recovered = fake::SignsIn {
        recovered: true,
        ..NOW
    };
    let old = fake::SignsIn {
        seconds_ago: PROVED_SECS + 1,
        ..NOW
    };
    for (who, how, why) in [
        (&who, old, "not_proved"),
        (&who, recovered, "not_proved"),
        (&other, NOW, "other_person"),
    ] {
        let mut browser = server.browser();
        let at = browser.arrive(&confirm, who, how).await;
        assert_eq!(at, format!("/#kolbxyzError={why}"));
        let answer = graphql(&server, &token, GRAVE[0]).await;
        assert_eq!(code(&answer), Some("CONFIRM_FIRST"));
    }
    assert_eq!(server.account.open_sign_ins(), 0);
}

/// Nothing changes for an administrator who has no kolbxyz account to prove anything with.
#[tokio::test]
async fn an_administrator_who_is_not_linked_yet_carries_on() {
    let server = server().await;
    let token = server.db.mint_device_token("alpha", "laptop").unwrap();
    assert_eq!(code(&graphql(&server, &token, GRAVE[0]).await), None);
}

/// Leaving is theirs to do, and never waits on kolbxyz.
#[tokio::test]
async fn deleting_one_s_own_account_needs_no_confirmation() {
    let server = server().await;
    server.linked("beta");
    let token = server.db.mint_device_token("beta", "phone").unwrap();
    let gone = graphql(&server, &token, GRAVE[4]).await;
    assert_eq!(gone["data"]["deleteAccount"], true, "{gone}");
}
