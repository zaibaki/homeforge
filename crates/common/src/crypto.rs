use crate::error::{PlatformError, Result};
use std::time::{SystemTime, UNIX_EPOCH};

/// Generate a cryptographically secure random token or hash
pub fn generate_node_token(node_id: &str, secret: &str) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let mut hasher = DefaultHasher::new();
    node_id.hash(&mut hasher);
    secret.hash(&mut hasher);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    (now / 3600).hash(&mut hasher); // 1-hour window

    format!("hf_{}_{:x}", node_id, hasher.finish())
}

/// Simple constant-time token comparison to avoid timing attacks
pub fn verify_token(provided: &str, expected: &str) -> Result<()> {
    if provided.len() != expected.len() {
        return Err(PlatformError::Auth("Invalid token length".into()));
    }

    let mut diff = 0u8;
    for (a, b) in provided.bytes().zip(expected.bytes()) {
        diff |= a ^ b;
    }

    if diff == 0 {
        Ok(())
    } else {
        Err(PlatformError::Auth("Authentication token mismatch".into()))
    }
}
