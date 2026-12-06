//! Secrets at rest (TECH.md «Secrets at rest»): OAuth tokens are sealed with AES-256-GCM under a key derived by
//! HKDF-SHA256 from the master key `GURU_TOKEN_KEY` (32 random bytes, base64). Every value gets a fresh random
//! 96-bit nonce; the associated data binds it to its row and field, so a sealed value copied to another account or
//! column does not open.

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use hkdf::Hkdf;
use rand::RngCore;
use sha2::Sha256;

const NONCE: usize = 12;
const INFO: &[u8] = b"guru oauth tokens v1";

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum SecretError {
    #[error("the token key must be 32 bytes in base64")]
    InvalidKey,
    #[error("a sealed value did not open")]
    Corrupt,
}

/// Seals and opens token values. Cloning shares nothing mutable.
#[derive(Clone)]
pub struct TokenCipher {
    cipher: Aes256Gcm,
}

impl std::fmt::Debug for TokenCipher {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TokenCipher(***)")
    }
}

impl TokenCipher {
    /// From the base64 master key (standard or URL-safe alphabet, padding optional).
    pub fn from_base64(raw: &str) -> Result<Self, SecretError> {
        let raw = raw.trim();
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(raw)
            .or_else(|_| base64::engine::general_purpose::STANDARD_NO_PAD.decode(raw))
            .or_else(|_| base64::engine::general_purpose::URL_SAFE.decode(raw))
            .or_else(|_| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(raw))
            .map_err(|_| SecretError::InvalidKey)?;
        if bytes.len() != 32 {
            return Err(SecretError::InvalidKey);
        }
        let hk = Hkdf::<Sha256>::new(None, &bytes);
        let mut key = [0u8; 32];
        hk.expand(INFO, &mut key)
            .map_err(|_| SecretError::InvalidKey)?;
        let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| SecretError::InvalidKey)?;
        Ok(Self { cipher })
    }

    /// `nonce ‖ ciphertext+tag`.
    pub fn seal(&self, plaintext: &str, aad: &[u8]) -> Vec<u8> {
        let mut nonce = [0u8; NONCE];
        rand::thread_rng().fill_bytes(&mut nonce);
        let sealed = self
            .cipher
            .encrypt(
                Nonce::from_slice(&nonce),
                Payload {
                    msg: plaintext.as_bytes(),
                    aad,
                },
            )
            .expect("AES-GCM encryption of a bounded value");
        let mut out = nonce.to_vec();
        out.extend_from_slice(&sealed);
        out
    }

    pub fn open(&self, sealed: &[u8], aad: &[u8]) -> Result<String, SecretError> {
        if sealed.len() < NONCE + 16 {
            return Err(SecretError::Corrupt);
        }
        let (nonce, body) = sealed.split_at(NONCE);
        let plain = self
            .cipher
            .decrypt(Nonce::from_slice(nonce), Payload { msg: body, aad })
            .map_err(|_| SecretError::Corrupt)?;
        String::from_utf8(plain).map_err(|_| SecretError::Corrupt)
    }
}

/// The associated data of a sealed field: the account id and the field name.
pub fn aad(account_id: &[u8], field: &str) -> Vec<u8> {
    let mut out = account_id.to_vec();
    out.push(b':');
    out.extend_from_slice(field.as_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

    #[test]
    fn tokens_round_trip_with_their_aad_only() {
        let c = TokenCipher::from_base64(KEY).unwrap();
        let a = c.seal("y0_token", b"acc:access");
        let b = c.seal("y0_token", b"acc:access");
        assert_ne!(a, b, "a fresh nonce per value");
        assert!(!a.windows(8).any(|w| w == b"y0_token"));
        assert_eq!(c.open(&a, b"acc:access").unwrap(), "y0_token");
        assert_eq!(c.open(&a, b"other:access"), Err(SecretError::Corrupt));
        let mut tampered = a.clone();
        *tampered.last_mut().unwrap() ^= 1;
        assert_eq!(c.open(&tampered, b"acc:access"), Err(SecretError::Corrupt));
        assert_eq!(c.open(&[1, 2], b""), Err(SecretError::Corrupt));
    }

    #[test]
    fn the_key_must_be_32_bytes() {
        assert!(TokenCipher::from_base64("c2hvcnQ=").is_err());
        assert!(TokenCipher::from_base64("not base64!").is_err());
        assert!(TokenCipher::from_base64(KEY.trim_end_matches('=')).is_ok());
        let other =
            TokenCipher::from_base64("HwAeAB0AHAAbABoAGQAYABcAFgAVABQAEwASABEAEAA=").unwrap();
        let sealed = TokenCipher::from_base64(KEY).unwrap().seal("x", b"a");
        assert_eq!(other.open(&sealed, b"a"), Err(SecretError::Corrupt));
    }
}
