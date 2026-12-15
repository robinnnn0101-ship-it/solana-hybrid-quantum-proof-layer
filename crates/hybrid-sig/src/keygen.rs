//! Key generation utilities for hybrid keypairs.

use super::*;
use rand::rngs::OsRng;

/// Generate a hybrid keypair with explicit algorithm tags.
pub fn generate_hybrid() -> HybridKeypair {
    HybridKeypair::generate()
}

/// Generate multiple hybrid keypairs (batch).
pub fn generate_batch(count: usize) -> Vec<HybridKeypair> {
    (0..count).map(|_| HybridKeypair::generate()).collect()
}

/// Derive binding from raw public key bytes.
pub fn binding_from_bytes(classical: &[u8], pq: &[u8]) -> [u8; 32] {
    hybrid_binding(classical, pq)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_generation() {
        let keys = generate_batch(4);
        assert_eq!(keys.len(), 4);
        let bindings: Vec<_> = keys.iter().map(|k| k.binding).collect();
        for i in 0..bindings.len() {
            for j in (i + 1)..bindings.len() {
                assert_ne!(bindings[i], bindings[j]);
            }
        }
    }
}
