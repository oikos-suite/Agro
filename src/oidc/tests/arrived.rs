//! What a finished sign-in leaves behind, and who it is given to.

use super::super::arrived::collect;
use super::*;

const PUBLIC: &str = "https://agro.example/api/v1/oidc/callback";

fn claims(sub: &str) -> Claims {
    Claims {
        sub: sub.into(),
        nonce: None,
        preferred_username: Some(sub.into()),
        email: None,
    }
}

/// A server where `beta` signs in through `config`'s provider.
fn known_to(config: &Config) -> AppState {
    use crate::db::identity::{AccountState, Role};
    let db = Db::new_in_memory().unwrap();
    db.create_account("beta", "four-word-pass", Role::Member, AccountState::Active)
        .unwrap();
    db.link_federated_identity("beta", &config.issuer, "beta", None)
        .unwrap();
    crate::login::tests::test_state(db)
}

/// Finishes `sub`'s sign-in: where the browser lands, and the cookies it has from then on.
fn finished(state: &AppState, config: &Config, sub: &str) -> (String, HeaderMap) {
    let response = finish_sign_in(state, config, &claims(sub));
    let location = response.headers()[header::LOCATION].to_str().unwrap();
    let mut browser = HeaderMap::new();
    if let Some(cookie) = response.headers().get(header::SET_COOKIE) {
        let cookie = cookie.to_str().unwrap().split(';').next().unwrap();
        browser.insert(header::COOKIE, cookie.parse().unwrap());
    }
    (urlencoding::decode(location).unwrap().into_owned(), browser)
}

async fn body(response: Response) -> serde_json::Value {
    let bytes = axum::body::to_bytes(response.into_body(), 65536).await;
    serde_json::from_slice(&bytes.unwrap()).unwrap()
}

/// The address a browser lands on says that a sign-in ended, and nothing that could be one.
#[tokio::test]
async fn a_session_is_given_to_the_browser_that_signed_in_once_and_never_in_an_address() {
    let config = unreachable_provider(PUBLIC);
    let state = known_to(&config);
    let (landed, browser) = finished(&state, &config, "beta");
    assert_eq!(landed, "/#sso");

    let (_, another) = started(&state, &config);
    let mut elsewhere = HeaderMap::new();
    elsewhere.insert(header::COOKIE, another.parse().unwrap());
    for stranger in [HeaderMap::new(), elsewhere] {
        let refused = collect(&state, &config, &stranger);
        assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    }

    let session = body(collect(&state, &config, &browser)).await;
    assert_eq!(session["username"], "beta");
    let token = session["token"].as_str().unwrap();
    let (account, _) = state.db.account_for_token(token).unwrap().unwrap();
    assert_eq!(account.username, "beta");
    let again = collect(&state, &config, &browser);
    assert_eq!(again.status(), StatusCode::BAD_REQUEST);
}

/// An administrator can have suspended somebody between the two steps.
#[tokio::test]
async fn a_session_is_not_given_to_somebody_suspended_meanwhile() {
    let config = unreachable_provider(PUBLIC);
    let state = known_to(&config);
    let (_, browser) = finished(&state, &config, "beta");
    state
        .db
        .set_account_state("beta", crate::db::identity::AccountState::Suspended)
        .unwrap();
    let refused = collect(&state, &config, &browser);
    assert_eq!(refused.status(), StatusCode::BAD_REQUEST);
    assert!(body(refused).await["token"].is_null());
}

/// Two ways in are fine until an account is linked: from then on kolbxyz alone decides who gets
/// in, and single sign-on would be a way round a suspension.
#[tokio::test]
async fn single_sign_on_leaves_the_door_to_kolbxyz() {
    let config = unreachable_provider(PUBLIC);
    let kolbxyz = crate::kolbxyz::Config {
        account: "https://account.example".into(),
        app: "agro".into(),
        key: "key".into(),
        home: "https://agro.example".into(),
        link_days: None,
        newcomers: Some(crate::db::identity::AccountState::Active),
        sealer: crate::sealing::Sealer::new("a-key-for-these-tests-only").unwrap(),
    };
    let state = AppState {
        kolbxyz: Some(crate::kolbxyz::Kolbxyz::new(kolbxyz).unwrap().into()),
        ..known_to(&config)
    };

    let (new, _) = finished(&state, &config, "gamma");
    assert!(new.contains("created with kolbxyz"), "{new}");
    assert_eq!(state.db.user_count().unwrap(), 1);

    let (landed, browser) = finished(&state, &config, "beta");
    assert_eq!(landed, "/#sso");
    let person = crate::db::kolbxyz::Person::for_tests("p1", "Beta");
    state.db.link_kolbxyz("beta", &person).unwrap();
    let too_late = body(collect(&state, &config, &browser)).await;
    let why = too_late["error"].as_str().unwrap();
    assert!(why.contains("signs in with kolbxyz"), "{why}");
    let (linked, _) = finished(&state, &config, "beta");
    assert!(linked.contains("signs in with kolbxyz"), "{linked}");
}
