//! Encrypting the few secrets this server has to be able to read back.
//!
//! Almost everything secret here is kept as a hash, or sealed by the client with a key this server
//! never sees. Two things cannot be: a second factor's secret, which has to be in the clear to
//! compute a code from, and the token that asks the kolbxyz account whether a sign-in still stands.
//! They are encrypted under a key from the environment, so a stolen database file alone does not
//! hand them over. Whoever has both the database and that key has them either way.

use aes_gcm::aead::{Aead, KeyInit, OsRng};
use aes_gcm::{AeadCore, Aes256Gcm, Key, Nonce};
use sha2::{Digest, Sha256};

const NONCE_LEN: usize = 12;

/// The key, ready to use. Neither `Debug` nor anything else that could put it in a log.
#[derive(Clone)]
pub struct Sealer(Aes256Gcm);

impl Sealer {
    /// The key derived from `AGRO_SECRET_KEY`, or from the file made beside the database without it.
    ///
    /// Fails loudly when there is none. A silent fallback to storing a secret in the clear is the
    /// kind of quiet downgrade that makes a security feature worse than not having one: the
    /// operator would believe the secrets were protected.
    pub fn from_env() -> Result<Self, String> {
        let raw = std::env::var("AGRO_SECRET_KEY")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .or_else(|| crate::secret_key_file::loaded().map(str::to_string))
            .ok_or(
                "No secret key is available: AGRO_SECRET_KEY is not set and the key file could \
                 not be created. Generate a key with `openssl rand -base64 32` and set it in the \
                 server's environment.",
            )?;
        Self::new(&raw)
    }

    /// Hashed rather than used raw, so that any passphrase an operator sets becomes 32 bytes. The
    /// input is expected to be generated and high-entropy, so a plain digest is the right
    /// primitive, for the same reason `credentials::hash_token` uses one.
    pub fn new(key: &str) -> Result<Self, String> {
        if key.len() < 16 {
            return Err("AGRO_SECRET_KEY is too short; use at least 16 characters".into());
        }
        let digest = Sha256::digest(key.as_bytes());
        Ok(Self(Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(&digest))))
    }

    /// Encrypts a secret for storage, as `base64url(nonce || ciphertext)`.
    pub fn seal(&self, secret: &str) -> Result<String, String> {
        let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
        let ciphertext = self
            .0
            .encrypt(&nonce, secret.as_bytes())
            .map_err(|_| "could not seal a secret".to_string())?;
        let mut blob = nonce.to_vec();
        blob.extend_from_slice(&ciphertext);
        Ok(base64_encode(&blob))
    }

    /// Reverses [`Self::seal`].
    pub fn unseal(&self, sealed: &str) -> Result<String, String> {
        let blob = base64_decode(sealed).ok_or("a stored secret is not valid base64")?;
        if blob.len() < NONCE_LEN {
            return Err("a stored secret is too short to contain a nonce".into());
        }
        let (nonce, ciphertext) = blob.split_at(NONCE_LEN);
        let plaintext = self
            .0
            .decrypt(Nonce::from_slice(nonce), ciphertext)
            .map_err(|_| {
                // Almost always a changed key rather than tampering, and the operator needs to be
                // told which of the two to go looking for.
                "could not open a stored secret — has AGRO_SECRET_KEY changed?".to_string()
            })?;
        String::from_utf8(plaintext).map_err(|_| "a stored secret is not valid UTF-8".into())
    }
}

/// True when a key is configured, so callers can refuse to *offer* what could not be stored.
pub fn is_configured() -> bool {
    Sealer::from_env().is_ok()
}

fn base64_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        let indices = [(n >> 18) & 63, (n >> 12) & 63, (n >> 6) & 63, n & 63];
        for &i in indices.iter().take(chunk.len() + 1) {
            out.push(ALPHABET[i as usize] as char);
        }
    }
    out
}

fn base64_decode(text: &str) -> Option<Vec<u8>> {
    let value = |c: u8| -> Option<u32> {
        Some(match c {
            b'A'..=b'Z' => (c - b'A') as u32,
            b'a'..=b'z' => (c - b'a') as u32 + 26,
            b'0'..=b'9' => (c - b'0') as u32 + 52,
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        })
    };
    let chars: Vec<u8> = text.trim().bytes().collect();
    let mut out = Vec::with_capacity(chars.len() / 4 * 3);
    for chunk in chars.chunks(4) {
        if chunk.len() < 2 {
            return None;
        }
        let mut n = 0u32;
        for (i, &c) in chunk.iter().enumerate() {
            n |= value(c)? << (18 - 6 * i);
        }
        for i in 0..chunk.len() - 1 {
            out.push(((n >> (16 - 8 * i)) & 0xff) as u8);
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "JBSWY3DPEHPK3PXP";

    fn sealer() -> Sealer {
        Sealer::new("test-key-that-is-long-enough").unwrap()
    }

    #[test]
    fn a_sealed_secret_opens_again_and_does_not_show() {
        let sealed = sealer().seal(SECRET).unwrap();
        assert!(!sealed.contains(SECRET));
        assert_eq!(sealer().unseal(&sealed).unwrap(), SECRET);
    }

    /// The same secret twice must not give identical ciphertext, or the nonce is not doing its job.
    #[test]
    fn sealing_is_randomised() {
        assert_ne!(
            sealer().seal(SECRET).unwrap(),
            sealer().seal(SECRET).unwrap()
        );
    }

    #[test]
    fn a_secret_sealed_under_a_different_key_does_not_open() {
        let sealed = sealer().seal(SECRET).unwrap();
        let other = Sealer::new("a-completely-different-key-value").unwrap();
        assert!(other.unseal(&sealed).is_err());
        assert!(Sealer::new("too short").is_err());
    }

    /// A garbled column must be an error, never a panic and never an empty secret.
    #[test]
    fn a_corrupt_sealed_secret_is_an_error() {
        for garbled in ["not-valid-base64!!!", "AAAA", ""] {
            assert!(sealer().unseal(garbled).is_err(), "{garbled:?}");
        }
    }
}
