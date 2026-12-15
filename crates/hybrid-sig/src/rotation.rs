//! Hybrid key rotation helpers.
//!
//! Allows safe rotation of classical or post-quantum keys while preserving
//! the security of the hybrid construction.

use super::*;
use sha2::{Digest, Sha256};

const ROTATE_DOMAIN: &[u8] = b"VEXLORE-HYBRID-ROTATE-v1";

/// Create a rotation statement that binds old and new hybrid keys.
pub fn create_rotation_message(
    old_binding: &[u8; 32],
    new_binding: &[u8; 32],
    timestamp: u64,
    nonce: &[u8],
) -> Vec<u8> {
    let mut msg = Vec::new();
    msg.extend_from_slice(ROTATE_DOMAIN);
    msg.extend_from_slice(old_binding);
    msg.extend_from_slice(new_binding);
    msg.extend_from_slice(&timestamp.to_le_bytes());
    msg.extend_from_slice(nonce);
    msg
}

/// Verify a rotation statement signed by the old hybrid keypair.
pub fn verify_rotation(
    old_kp: &HybridKeypair,
    new_binding: &[u8; 32],
    timestamp: u64,
    nonce: &[u8],
    signature: &HybridSignature,
) -> bool {
    let message = create_rotation_message(&old_kp.binding, new_binding, timestamp, nonce);
    verify_hybrid(
        &old_kp.classical_pk,
        &old_kp.pq_pk,
        &message,
        signature,
    )
}
