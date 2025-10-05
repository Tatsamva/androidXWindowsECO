// src/token.rs
use sha2::{Sha256, Digest};
use chrono::Utc;
use hex;

pub fn generate_ephemeral_token(secret: &str) -> String {
    let now = Utc::now().timestamp() / 1300; // 20 seconds epoch
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(now.to_string().as_bytes());
    hex::encode(hasher.finalize())
}
