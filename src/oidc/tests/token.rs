//! What makes an ID token believable: the provider's signature, and that it was meant for here.

use super::super::token::{base64url, verify_id_token, Jwks};
use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::rsa::{KeyPair as RsaKey, KeySize};
use aws_lc_rs::signature::{KeyPair, RsaPublicKeyComponents, RSA_PKCS1_SHA256};
use serde_json::{json, Value};

const ISSUER: &str = "https://id.example.com";

fn a_key() -> RsaKey {
    RsaKey::generate(KeySize::Rsa2048).unwrap()
}

fn modulus(key: &RsaKey) -> Vec<u8> {
    RsaPublicKeyComponents::from(key.public_key()).n
}

/// What the provider publishes about `key`, under the name `k1`.
fn published(key: &RsaKey) -> Jwks {
    let numbers = RsaPublicKeyComponents::<Vec<u8>>::from(key.public_key());
    let key = json!({
        "kty": "RSA", "use": "sig", "alg": "RS256", "kid": "k1",
        "n": base64url(&numbers.n), "e": base64url(&numbers.e),
    });
    Jwks { keys: vec![key] }
}

fn unsigned(alg: &str, claims: &Value) -> String {
    let header = json!({ "alg": alg, "typ": "JWT", "kid": "k1" });
    let part = |value: &Value| base64url(value.to_string().as_bytes());
    format!("{}.{}", part(&header), part(claims))
}

fn signed(key: &RsaKey, claims: &Value) -> String {
    let message = unsigned("RS256", claims);
    let mut signature = vec![0; key.public_modulus_len()];
    let random = SystemRandom::new();
    key.sign(
        &RSA_PKCS1_SHA256,
        &random,
        message.as_bytes(),
        &mut signature,
    )
    .unwrap();
    format!("{message}.{}", base64url(&signature))
}

fn about_beta() -> Value {
    let in_a_minute = chrono::Utc::now().timestamp() + 60;
    json!({ "iss": ISSUER, "aud": "agro", "sub": "beta", "nonce": "n", "exp": in_a_minute })
}

#[test]
fn a_token_the_provider_signed_for_this_server_is_believed() {
    let key = a_key();
    let token = signed(&key, &about_beta());
    let claims = verify_id_token(&token, &published(&key), ISSUER, "agro").unwrap();
    assert_eq!(claims.sub, "beta");
    assert_eq!(claims.nonce.as_deref(), Some("n"));
}

#[test]
fn a_token_somebody_else_signed_is_refused() {
    let key = a_key();
    let keys = published(&key);

    let by_another_key = signed(&a_key(), &about_beta());
    assert!(verify_id_token(&by_another_key, &keys, ISSUER, "agro").is_err());

    // The provider's public key is known to everybody: it is never a shared secret.
    let message = unsigned("HS256", &about_beta());
    let secret = aws_lc_rs::hmac::Key::new(aws_lc_rs::hmac::HMAC_SHA256, &modulus(&key));
    let tag = aws_lc_rs::hmac::sign(&secret, message.as_bytes());
    let by_the_public_key = format!("{message}.{}", base64url(tag.as_ref()));
    assert!(verify_id_token(&by_the_public_key, &keys, ISSUER, "agro").is_err());

    let by_nobody = format!("{}.", unsigned("none", &about_beta()));
    assert!(verify_id_token(&by_nobody, &keys, ISSUER, "agro").is_err());
}

#[test]
fn a_token_meant_for_another_place_or_time_is_refused() {
    let key = a_key();
    let long_ago = chrono::Utc::now().timestamp() - 3600;
    for (claim, wrong) in [
        ("iss", json!("https://another.example.com")),
        ("aud", json!("another-app")),
        ("exp", json!(long_ago)),
    ] {
        let mut claims = about_beta();
        claims[claim] = wrong;
        let token = signed(&key, &claims);
        let refused = verify_id_token(&token, &published(&key), ISSUER, "agro");
        assert!(refused.is_err(), "a wrong {claim} was believed");
    }
}
