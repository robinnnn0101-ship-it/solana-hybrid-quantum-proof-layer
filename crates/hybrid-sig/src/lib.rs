//! Hybrid Quantum-Proof Signature Layer for Solana
//!
//! Binds Ed25519 (classical) with post-quantum signatures (ML-DSA / Dilithium).
//! Provides a practical path to quantum resistance without breaking Solana compatibility.
//!
//! # Status
//! Reference design + binding logic. Full PQ algorithm integration forthcoming.
//!
//! # Security
//! See `/docs/hybrid-scheme.md` and `/docs/threat-model.md`.

use sha2::{Digest, Sha256};
use ed25519_dalek::{SigningKey, VerifyingKey, Signature, Signer, Verifier};

/// Domain separator for hybrid binding to prevent cross-protocol attacks.
const DOMAIN: &[u8] = b"VEXLORE-HYBRID-QP-SOLANA-v1";

/// Compute the hybrid public key binding hash.
pub fn hybrid_binding(classical_pk: &[u8], pq_pk: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(DOMAIN);
    hasher.update(classical_pk);
    hasher.update(pq_pk);
    hasher.finalize().into()
}

/// Hybrid signature container (classical + placeholder for PQ).
#[derive(Debug, Clone)]
pub struct HybridSignature {
    pub classical: Signature,
    /// Placeholder: in full implementation this will be ML-DSA signature bytes.
    pub pq_signature: Vec<u8>,
    pub binding: [u8; 32],
}

/// Generate a classical Solana-compatible keypair (Ed25519).
pub fn generate_classical_keypair() -> (SigningKey, VerifyingKey) {
    let signing = SigningKey::generate(&mut rand::thread_rng());
    let verifying = signing.verifying_key();
    (signing, verifying)
}

/// Create a hybrid signature over a message.
///
/// In production the PQ signature is produced by ML-DSA.Sign.
pub fn sign_hybrid(
    classical_sk: &SigningKey,
    classical_pk: &VerifyingKey,
    pq_pk: &[u8],
    message: &[u8],
) -> HybridSignature {
    let binding = hybrid_binding(classical_pk.as_bytes(), pq_pk);

    // Message to be signed includes the binding for integrity
    let mut signed_payload = message.to_vec();
    signed_payload.extend_from_slice(&binding);

    let classical_sig = classical_sk.sign(&signed_payload);

    // Placeholder PQ signature (real implementation replaces this)
    let pq_sig = vec![0u8; 32]; // stub

    HybridSignature {
        classical: classical_sig,
        pq_signature: pq_sig,
        binding,
    }
}

/// Verify the classical half of a hybrid signature (always available today).
pub fn verify_classical(
    classical_pk: &VerifyingKey,
    message: &[u8],
    hybrid_sig: &HybridSignature,
) -> bool {
    let mut signed_payload = message.to_vec();
    signed_payload.extend_from_slice(&hybrid_sig.binding);

    classical_pk.verify(&signed_payload, &hybrid_sig.classical).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_binding_deterministic() {
        let pk_c = [1u8; 32];
        let pk_pq = [2u8; 32];
        let b1 = hybrid_binding(&pk_c, &pk_pq);
        let b2 = hybrid_binding(&pk_c, &pk_pq);
        assert_eq!(b1, b2);
    }

    #[test]
    fn classical_sign_verify_roundtrip() {
        let (sk, pk) = generate_classical_keypair();
        let pq_pk = [42u8; 32];
        let msg = b"quantum-proof solana transaction";

        let sig = sign_hybrid(&sk, &pk, &pq_pk, msg);
        assert!(verify_classical(&pk, msg, &sig));
    }
}
