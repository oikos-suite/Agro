use super::flow::*;
use super::start::{begin_flow, complete_flow, CallbackQuery};
use super::*;
use crate::db::Db;
use crate::AppState;
use axum::http::{header, HeaderMap};
use sha2::{Digest, Sha256};
use std::time::{Duration, Instant};

mod arrived;
mod token;

pub(super) fn clear_env() {
    for key in [
        "AGRO_OIDC_ISSUER",
        "AGRO_OIDC_CLIENT_ID",
        "AGRO_OIDC_CLIENT_SECRET",
        "AGRO_OIDC_REDIRECT_URI",
    ] {
        std::env::remove_var(key);
    }
}

/// A half-configured provider must read as absent. The alternative is a button that appears and
/// then fails, which is worse than no button.
#[test]
pub(super) fn a_partial_configuration_is_no_configuration() {
    clear_env();
    std::env::set_var("AGRO_OIDC_ISSUER", "https://id.example.com");
    std::env::set_var("AGRO_OIDC_CLIENT_ID", "agro");
    assert!(Config::from_env().is_none());
    clear_env();
}

#[test]
pub(super) fn a_flow_is_single_use() {
    let store = FlowStore::new();
    store.insert(
        "state-one".into(),
        PendingFlow {
            started: Instant::now(),
            nonce: "n".into(),
            pkce_verifier: "v".into(),
            link_to: None,
            browser: "b".into(),
        },
    );
    assert!(store.take("state-one").is_some());
    assert!(
        store.take("state-one").is_none(),
        "a redeemed state must not work twice"
    );
}

#[test]
pub(super) fn an_expired_flow_is_refused() {
    let store = FlowStore::new();
    store.insert(
        "old".into(),
        PendingFlow {
            started: Instant::now() - FLOW_TTL - Duration::from_secs(1),
            nonce: "n".into(),
            pkce_verifier: "v".into(),
            link_to: None,
            browser: "b".into(),
        },
    );
    assert!(store.take("old").is_none());
}

#[test]
pub(super) fn an_unknown_state_is_refused() {
    assert!(FlowStore::new().take("never-issued").is_none());
}

/// The PKCE challenge is the SHA-256 of the verifier, base64url with no padding.
#[test]
pub(super) fn the_pkce_challenge_is_the_hash_of_the_verifier() {
    // RFC 7636 Appendix B.
    let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    let challenge = base64url(Sha256::digest(verifier.as_bytes()).as_slice());
    assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
}

#[test]
pub(super) fn random_tokens_are_url_safe_and_unique() {
    let a = random_token();
    let b = random_token();
    assert_ne!(a, b);
    assert!(a
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
}

/// A provider's error text must not be able to carry markup into the page.
#[test]
pub(super) fn a_failure_message_is_encoded_into_the_fragment() {
    let response = fail("<script>alert(1)</script>");
    let location = response
        .headers()
        .get("location")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();
    assert!(!location.contains("<script>"), "{location}");
    assert!(location.starts_with("/#ssoError="));
}

/// A provider nothing answers for, so a flow that is accepted fails at the exchange and one that is
/// refused never gets there. Built by hand because the environment is shared between tests.
fn unreachable_provider(redirect_uri: &str) -> Config {
    Config {
        issuer: "http://127.0.0.1:1".into(),
        client_id: "agro".into(),
        client_secret: "secret".into(),
        redirect_uri: redirect_uri.into(),
        display_name: "SSO".into(),
        scopes: "openid".into(),
    }
}

/// Starts a flow and hands back its `state` and the whole `Set-Cookie` that came with it.
fn started(state: &AppState, config: &Config) -> (String, String) {
    let response = begin_flow(state, config, None);
    let header = |name| {
        let value = response.headers().get(name);
        value.map_or("", |v| v.to_str().unwrap()).to_string()
    };
    let location = reqwest::Url::parse(&header(header::LOCATION)).unwrap();
    let (_, flow_state) = location.query_pairs().find(|(k, _)| k == "state").unwrap();
    (flow_state.into_owned(), header(header::SET_COOKIE))
}

/// Comes back from the provider with that `state`, and says why Agro refused.
async fn refusal(state: &AppState, config: &Config, flow_state: String, cookie: &str) -> String {
    let mut headers = HeaderMap::new();
    headers.insert(header::COOKIE, cookie.parse().unwrap());
    let query = CallbackQuery {
        code: Some("code".into()),
        state: Some(flow_state),
        error: None,
    };
    let response = complete_flow(state, config, &headers, query).await;
    let location = response.headers()[header::LOCATION].to_str().unwrap();
    urlencoding::decode(location).unwrap().into_owned()
}

/// Without this, someone could start a sign-in, stop before the last step and have another person
/// open the final address: that person would then be using, and filling, an account that is not
/// theirs, or would have a stranger's identity linked to a flow they never saw.
#[tokio::test]
async fn a_flow_can_only_be_finished_by_the_browser_that_started_it() {
    let state = crate::login::tests::test_state(Db::new_in_memory().unwrap());
    let config = unreachable_provider("https://agro.example/api/v1/oidc/callback");
    const ELSEWHERE: &str = "started in this browser";

    let (flow_state, cookie) = started(&state, &config);
    let own_cookie = cookie.split(';').next().unwrap().to_string();
    let own = refusal(&state, &config, flow_state, &format!("a=b; {own_cookie}")).await;
    assert!(own.contains("could not be verified"), "{own}");

    let (flow_state, _) = started(&state, &config);
    let without = refusal(&state, &config, flow_state, "a=b").await;
    assert!(without.contains(ELSEWHERE), "{without}");

    let (flow_state, _) = started(&state, &config);
    let with_another = refusal(&state, &config, flow_state, &own_cookie).await;
    assert!(with_another.contains(ELSEWHERE), "{with_another}");
}

/// `__Host-` is what stops another site under the same domain from planting the value, and a
/// browser only accepts that name over https.
#[tokio::test]
async fn the_cookie_is_as_strict_as_the_address_allows() {
    let state = crate::login::tests::test_state(Db::new_in_memory().unwrap());

    let public = unreachable_provider("https://agro.example/api/v1/oidc/callback");
    let (_, cookie) = started(&state, &public);
    assert!(cookie.starts_with("__Host-agro_oidc="), "{cookie}");
    for attribute in ["; Secure", "; HttpOnly", "; SameSite=Lax", "; Path=/"] {
        assert!(cookie.contains(attribute), "{attribute} in {cookie}");
    }

    let local = unreachable_provider("http://192.168.1.10:8700/api/v1/oidc/callback");
    let (_, cookie) = started(&state, &local);
    assert!(cookie.starts_with("agro_oidc="), "{cookie}");
    assert!(!cookie.contains("Secure"), "{cookie}");
    assert!(cookie.contains("; HttpOnly"), "{cookie}");
}
