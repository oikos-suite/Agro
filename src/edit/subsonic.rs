//! Asking the music server whether a username and password administer it.

use super::EditTarget;
use md5::{Digest, Md5};
use rand::RngCore;

/// The Subsonic API version Agro speaks. 1.13.0 introduced token authentication.
const API_VERSION: &str = "1.16.1";
const CLIENT: &str = "agro";
const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

#[derive(Debug, PartialEq)]
pub enum VerifyError {
    /// The server said the username or password is wrong.
    BadCredentials,
    /// The account exists but does not administer the server.
    NotAdmin,
    /// The server could not be reached, or did not answer like a Subsonic server.
    Unreachable(String),
}

/// `t` and `s` for token authentication: md5(password + salt), and the salt.
///
/// MD5 here is the protocol's, not a choice: it is the only token scheme Subsonic servers accept,
/// the alternative being the password itself on the query string. Nothing relies on it as a hash.
pub fn token_for(password: &str, salt: &str) -> String {
    let mut hasher = Md5::new(); // NOSONAR: Subsonic token authentication is defined as md5(password + salt).
    hasher.update(password.as_bytes());
    hasher.update(salt.as_bytes());
    hex::encode(hasher.finalize())
}

fn fresh_salt() -> String {
    let mut bytes = [0u8; 12];
    rand::thread_rng().fill_bytes(&mut bytes);
    hex::encode(bytes)
}

/// Calls `getUser` for the account itself, signed with its own password.
///
/// A wrong password fails authentication (Subsonic error 40) before `getUser` runs, so one call
/// answers both questions: is this the account's password, and is the account an administrator.
pub async fn verify_admin(
    http: &reqwest::Client,
    target: &EditTarget,
    username: &str,
    password: &str,
) -> Result<(), VerifyError> {
    let salt = fresh_salt();
    let token = token_for(password, &salt);
    let url = target
        .endpoint("getUser")
        .map_err(VerifyError::Unreachable)?;
    let response = http
        .get(url)
        .query(&[
            ("u", username),
            ("t", token.as_str()),
            ("s", salt.as_str()),
            ("v", API_VERSION),
            ("c", CLIENT),
            ("f", "json"),
            ("username", username),
        ])
        .timeout(TIMEOUT)
        .send()
        .await
        // The error's text can carry the request URL, and with it the token: keep only its kind.
        .map_err(|e| VerifyError::Unreachable(describe(&e)))?;
    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|_| VerifyError::Unreachable("the answer was not Subsonic JSON".to_string()))?;
    read_answer(&body)
}

fn describe(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        "the server did not answer in time".to_string()
    } else if error.is_connect() {
        "could not connect to the server".to_string()
    } else {
        "the request to the server failed".to_string()
    }
}

/// Reads a `getUser` answer. Separate from the request so it can be tested without a server.
pub fn read_answer(body: &serde_json::Value) -> Result<(), VerifyError> {
    let Some(answer) = body.get("subsonic-response") else {
        return Err(VerifyError::Unreachable(
            "the answer was not a Subsonic response".to_string(),
        ));
    };
    match answer.get("status").and_then(|s| s.as_str()) {
        Some("ok") => {}
        Some("failed") => {
            let code = answer
                .get("error")
                .and_then(|e| e.get("code"))
                .and_then(|c| c.as_i64());
            return Err(match code {
                // 40: wrong username or password. 41: token authentication refused for LDAP users.
                Some(40) | Some(41) => VerifyError::BadCredentials,
                // 50: the user is not authorised for the operation.
                Some(50) => VerifyError::NotAdmin,
                _ => VerifyError::Unreachable(format!(
                    "the server refused with code {}",
                    code.map_or("none".to_string(), |c| c.to_string())
                )),
            });
        }
        _ => {
            return Err(VerifyError::Unreachable(
                "the answer had no status".to_string(),
            ))
        }
    }
    let admin = answer
        .get("user")
        .and_then(|u| u.get("adminRole"))
        .and_then(|a| a.as_bool());
    match admin {
        Some(true) => Ok(()),
        Some(false) => Err(VerifyError::NotAdmin),
        None => Err(VerifyError::Unreachable(
            "the answer did not say whether the account is an admin".to_string(),
        )),
    }
}
