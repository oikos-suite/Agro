//! The second factor: RFC 6238 time-based one-time passwords.
//!
//! A passphrase is one secret, and one secret is one theft away from an account. This adds a second
//! that lives on a device rather than in a database, so a leaked passphrase — from a backup, a
//! reused password, a shoulder — is no longer enough on its own.
//!
//! **Why the secret is encrypted and the vault key is not.** The settings vault
//! ([`crate::db::identity::Db::vault_envelope`]) is sealed by the *client*, and the server genuinely
//! cannot open it. A TOTP secret cannot work that way: verifying a code means computing it, which
//! means holding the secret in the clear at verification time. The best available property is
//! therefore weaker but still worth having — the secret is encrypted at rest under a key from the
//! environment ([`crate::sealing`]), so a stolen database file alone does not hand over anybody's second
//! factor. Someone who has both the database *and* the server's environment has everything either
//! way, and no arrangement of this module changes that.
//!
//! **Why enrolment is two steps.** [`crate::db::identity::Db::begin_totp_enrolment`] writes a secret;
//! nothing enforces it until [`crate::db::identity::Db::confirm_totp_enrolment`] has seen a code
//! computed from it. A one-step version locks out anyone whose authenticator failed to scan the QR
//! — the failure mode of a second factor is always lockout, and the design should make the
//! recoverable ordering the only one available.
//!
//! **Why there is a replay guard.** A code is valid for a whole time step, plus the neighbouring
//! ones for clock skew. Without recording which step was accepted, a code observed once can be
//! replayed inside that window. [`crate::db::identity::Db::verify_totp`] refuses a step it has
//! already accepted.

use crate::sealing::Sealer;
use rand::RngCore;
use sha2::{Digest, Sha256};
use totp_rs::{Algorithm, Builder, Secret, Totp};

/// Digits in a code. Six, because that is what every authenticator app shows.
const DIGITS: u8 = 6;

/// Seconds per step.
const STEP: u64 = 30;

/// How many steps either side of now are accepted, for clock drift between the phone and the
/// server. One step is ±30 seconds, which covers ordinary drift without widening the window a
/// guess has to hit.
const SKEW: u16 = 1;

/// How many recovery codes are issued at enrolment.
const RECOVERY_CODE_COUNT: usize = 10;

/// A freshly generated secret, ready to be shown once and then confirmed.
pub struct Enrolment {
    /// Base32, for typing into an authenticator by hand.
    pub secret_base32: String,
    /// The `otpauth://` URI, for the QR code.
    pub otpauth_uri: String,
    /// The sealed form, for the database.
    pub sealed: String,
}

/// Builds a `Totp` from a base32 secret, or `None` if the secret is unusable.
fn totp_for(secret_base32: &str) -> Option<Totp> {
    let secret = Secret::try_from_base32(secret_base32).ok()?;
    Builder::new()
        .with_algorithm(Algorithm::SHA1)
        .with_digits(DIGITS)
        .with_skew(SKEW)
        .with_step_duration(STEP)
        .with_secret(secret)
        .build()
        .ok()
}

/// Generates a new secret for `username`.
///
/// The issuer is what the authenticator app shows above the code, so it names the server rather
/// than the software: a user with three self-hosted things called "Agro" cannot tell them apart.
pub fn begin(username: &str) -> Result<Enrolment, String> {
    let mut bytes = [0u8; 20];
    rand::thread_rng().fill_bytes(&mut bytes);
    let secret = Secret::new(bytes.to_vec().into_boxed_slice());
    let secret_base32 = secret.to_base32();

    let issuer = std::env::var("AGRO_TOTP_ISSUER")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "Agro".to_string());

    let uri = format!(
        "otpauth://totp/{}:{}?secret={}&issuer={}&algorithm=SHA1&digits={}&period={}",
        urlencoding::encode(&issuer),
        urlencoding::encode(username),
        secret_base32,
        urlencoding::encode(&issuer),
        DIGITS,
        STEP,
    );

    Ok(Enrolment {
        sealed: Sealer::from_env()?.seal(&secret_base32)?,
        secret_base32,
        otpauth_uri: uri,
    })
}

/// Checks `code` against `secret_base32` at `now`, returning the time step it matched.
///
/// The step is returned rather than a bare bool so the caller can refuse a step it has already
/// accepted — see the replay note in the module docs. `None` means the code is wrong.
pub fn verify(secret_base32: &str, code: &str, now: u64) -> Option<u64> {
    let code = code.trim();
    // Length and shape are checked first so a malformed input cannot reach the comparison at all.
    if code.len() != DIGITS as usize || !code.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    // `check` returns the step it matched rather than a bool, precisely so a caller can refuse a
    // step it has already accepted. RFC 6238 §5.2 requires that, and the library documents that it
    // does not do it for you — `Db::verify_totp` is where it is done.
    totp_for(secret_base32)?.check(code, now)
}

/// Computes the code for a given secret and instant — the authenticator's side of the exchange.
///
/// Exists so tests can act as the phone. Production code never needs this: the server's job is to
/// *check* a code, and generating one is only useful to whoever is supposed to be holding the
/// secret.
#[cfg(test)]
pub fn generate_at(secret_base32: &str, at: u64) -> Option<String> {
    Some(totp_for(secret_base32)?.generate(at).to_string())
}

/// Mints recovery codes: the way back in when the authenticator is gone.
///
/// Returned in the clear exactly once. The database keeps SHA-256 digests — these are generated and
/// high-entropy, so there is no dictionary to run against them and Argon2 would only make the
/// verification path expensive, which is the same argument `credentials` makes about tokens.
pub fn mint_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODE_COUNT)
        .map(|_| {
            let mut bytes = [0u8; 8];
            rand::thread_rng().fill_bytes(&mut bytes);
            // Grouped with a dash because these get written down by hand.
            let hex = hex::encode(bytes);
            format!("{}-{}", &hex[..8], &hex[8..])
        })
        .collect()
}

/// The stored form of a recovery code. Case- and dash-insensitive, because these are typed by a
/// person reading their own handwriting.
pub fn hash_recovery_code(code: &str) -> String {
    let normalised: String = code
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    hex::encode(Sha256::digest(normalised.as_bytes()))
}

#[cfg(test)]
pub(crate) mod tests;
