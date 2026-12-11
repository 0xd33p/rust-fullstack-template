use rand::TryRng;
use rand::rngs::SysRng;
use sha2::{Digest, Sha256};

use super::error::AuthError;

pub(super) struct NewToken {
    pub(super) raw: String,
    pub(super) hash: Vec<u8>,
}

pub(super) fn generate() -> Result<NewToken, AuthError> {
    let mut bytes = [0_u8; 32];
    SysRng
        .try_fill_bytes(&mut bytes)
        .map_err(|e| AuthError::Token(e.to_string()))?;
    let raw = hex::encode(bytes);
    let hash = hash_raw(&raw);
    Ok(NewToken { raw, hash })
}

pub(super) fn hash_raw(raw: &str) -> Vec<u8> {
    Sha256::digest(raw.as_bytes()).to_vec()
}
