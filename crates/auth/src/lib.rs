//! Credentials and session tokens. Pure CPU work; callers run hashing on a blocking thread.

use argon2::Argon2;
use argon2::password_hash::{
    PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng,
};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use rand::RngCore;
use sha2::{Digest, Sha256};
use thiserror::Error;

pub const PASSWORD_MIN_CHARS: usize = 10;
pub const PASSWORD_MAX_BYTES: usize = 1024;
pub const SESSION_TTL_DAYS: i64 = 30;
pub const SESSION_COOKIE: &str = "guru_session";

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CredentialError {
    #[error("email is invalid")]
    InvalidEmail,
    #[error("name is empty")]
    EmptyName,
    #[error("password is shorter than {PASSWORD_MIN_CHARS} characters")]
    PasswordTooShort,
    #[error("password is too long")]
    PasswordTooLong,
}

/// Trim and lower-case an email; reject obviously invalid ones. Full validation is a confirmation email (later phase).
pub fn normalize_email(raw: &str) -> Result<String, CredentialError> {
    let email = raw.trim().to_lowercase();
    let valid = email.len() <= 254
        && !email.chars().any(char::is_whitespace)
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        });
    if valid {
        Ok(email)
    } else {
        Err(CredentialError::InvalidEmail)
    }
}

pub fn normalize_name(raw: &str) -> Result<String, CredentialError> {
    let name = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if name.is_empty() {
        Err(CredentialError::EmptyName)
    } else {
        Ok(name)
    }
}

pub fn validate_password(password: &str) -> Result<(), CredentialError> {
    if password.len() > PASSWORD_MAX_BYTES {
        return Err(CredentialError::PasswordTooLong);
    }
    if password.chars().count() < PASSWORD_MIN_CHARS {
        return Err(CredentialError::PasswordTooShort);
    }
    Ok(())
}

pub fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .expect("argon2 hashing with default params cannot fail")
        .to_string()
}

pub fn verify_password(password: &str, phc: &str) -> bool {
    PasswordHash::new(phc)
        .map(|hash| {
            Argon2::default()
                .verify_password(password.as_bytes(), &hash)
                .is_ok()
        })
        .unwrap_or(false)
}

/// Verify against a fixed dummy hash so unknown emails cost the same time as wrong passwords.
pub fn burn_password_check(password: &str) {
    static DUMMY: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    let phc = DUMMY.get_or_init(|| hash_password("dummy-password-for-timing"));
    let _ = verify_password(password, phc);
}

/// A new random session token (sent in the cookie) and its SHA-256 (stored in the DB).
pub fn new_session_token() -> (String, Vec<u8>) {
    let mut bytes = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let token = URL_SAFE_NO_PAD.encode(bytes);
    let hash = hash_session_token(&token);
    (token, hash)
}

pub fn hash_session_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_round_trip() {
        let phc = hash_password("correct horse battery");
        assert!(verify_password("correct horse battery", &phc));
        assert!(!verify_password("wrong horse battery", &phc));
    }

    #[test]
    fn verify_rejects_malformed_hash() {
        assert!(!verify_password("x", "not-a-phc-string"));
    }

    #[test]
    fn email_normalisation() {
        assert_eq!(
            normalize_email("  Foo@Example.COM ").unwrap(),
            "foo@example.com"
        );
        for bad in [
            "",
            "foo",
            "@example.com",
            "foo@",
            "foo@example",
            "foo@.com",
            "a b@example.com",
        ] {
            assert_eq!(
                normalize_email(bad),
                Err(CredentialError::InvalidEmail),
                "{bad}"
            );
        }
    }

    #[test]
    fn password_rules_count_characters() {
        assert_eq!(
            validate_password("короткий"),
            Err(CredentialError::PasswordTooShort)
        );
        assert!(validate_password("достаточно длинный").is_ok());
        assert_eq!(
            validate_password(&"a".repeat(PASSWORD_MAX_BYTES + 1)),
            Err(CredentialError::PasswordTooLong)
        );
    }

    #[test]
    fn session_tokens_are_unique_and_hash_matches() {
        let (t1, h1) = new_session_token();
        let (t2, _) = new_session_token();
        assert_ne!(t1, t2);
        assert_eq!(t1.len(), 43);
        assert_eq!(hash_session_token(&t1), h1);
    }
}
