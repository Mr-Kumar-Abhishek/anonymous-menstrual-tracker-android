use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use hmac::Hmac;
use pbkdf2::pbkdf2;
use rand::RngCore;
use sha2::Sha256;
use thiserror::Error;

use crate::model::CycleLog;

/// Magic header for encrypted Anonymous Menstrual Tracker containers (`AMT1`).
pub const AMT_MAGIC: &[u8; 4] = b"AMT1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 12;
const HEADER_LEN: usize = 4 + SALT_LEN + NONCE_LEN;
const PBKDF2_ITERS: u32 = 100_000;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("invalid container magic (expected AMT1)")]
    InvalidMagic,
    #[error("truncated encrypted container")]
    Truncated,
    #[error("authentication failed (wrong PIN or corrupted data)")]
    WrongPinOrCorrupt,
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("UTF-8 error: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),
}

fn derive_key(pin: &str, salt: &[u8]) -> [u8; 32] {
    let mut key = [0u8; 32];
    let _ = pbkdf2::<Hmac<Sha256>>(pin.as_bytes(), salt, PBKDF2_ITERS, &mut key);
    key
}

/// Encrypts `log` with AES-256-GCM using a key derived from `pin` via PBKDF2-HMAC-SHA256.
pub fn encrypt_log(log: &CycleLog, pin: &str) -> Result<Vec<u8>, CryptoError> {
    let plaintext = serde_json::to_vec(log)?;
    let mut salt = [0u8; SALT_LEN];
    let mut nonce_bytes = [0u8; NONCE_LEN];
    rand::thread_rng().fill_bytes(&mut salt);
    rand::thread_rng().fill_bytes(&mut nonce_bytes);

    let key = derive_key(pin, &salt);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| CryptoError::WrongPinOrCorrupt)?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|_| CryptoError::WrongPinOrCorrupt)?;

    let mut out = Vec::with_capacity(HEADER_LEN + ciphertext.len());
    out.extend_from_slice(AMT_MAGIC);
    out.extend_from_slice(&salt);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&ciphertext);
    Ok(out)
}

/// Decrypts an `AMT1` container created by `encrypt_log`.
pub fn decrypt_log(bytes: &[u8], pin: &str) -> Result<CycleLog, CryptoError> {
    if bytes.len() < HEADER_LEN + 16 {
        return Err(CryptoError::Truncated);
    }
    if &bytes[..4] != AMT_MAGIC {
        return Err(CryptoError::InvalidMagic);
    }

    let salt = &bytes[4..4 + SALT_LEN];
    let nonce_bytes = &bytes[4 + SALT_LEN..HEADER_LEN];
    let ciphertext = &bytes[HEADER_LEN..];

    let key = derive_key(pin, salt);
    let cipher = Aes256Gcm::new_from_slice(&key).map_err(|_| CryptoError::WrongPinOrCorrupt)?;
    let nonce = Nonce::from_slice(nonce_bytes);
    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|_| CryptoError::WrongPinOrCorrupt)?;

    let json = String::from_utf8(plaintext)?;
    let log: CycleLog = serde_json::from_str(&json)?;
    Ok(log)
}
