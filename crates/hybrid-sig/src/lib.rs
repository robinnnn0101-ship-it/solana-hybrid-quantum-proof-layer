//! Hybrid Quantum-Proof Signature Layer for Solana
//!
//! Combines Ed25519 (classical, Solana-native) with ML-DSA-65 (NIST FIPS 204 / Dilithium).
//! Provides immediate compatibility + long-term quantum resistance.
//!
//! # Hybrid Binding
//! Both public keys are bound via SHA-256 domain-separated hash.
//! Signatures cover the message + binding to prevent substitution attacks.

pub mod error;
pub mod rotation;
pub mod types;
pub mod verify;
pub mod keygen;

use sha2::{Digest, Sha256};
use ed25519_dalek::{SigningKey as EdSigningKey, VerifyingKey as EdVerifyingKey, Signature as EdSignature, Signer, Verifier};
use ml_dsa::{MlDsa65, Keypair as MlDsaKeypair, SigningKey as MlDsaSigningKey, VerifyingKey as MlDsaVerifyingKey, Signature as MlDsaSignature};
use rand::rngs::OsRng;

pub use error::HybridError;

/// Domain separator for hybrid binding.
const DOMAIN: &[u8] = b"VEXLORE-HYBRID-QP-SOLANA-v1";

/// Compute binding hash of classical + PQ public keys.
pub fn hybrid_binding(classical_pk: &[u8], pq_pk: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(DOMAIN);
    hasher.update(classical_pk);
    hasher.update(pq_pk);
    hasher.finalize().into()
}

/// Full hybrid keypair (classical + post-quantum).
#[derive(Debug)]
pub struct HybridKeypair {
    pub classical_sk: EdSigningKey,
    pub classical_pk: EdVerifyingKey,
    pub pq_sk: MlDsaSigningKey<MlDsa65>,
    pub pq_pk: MlDsaVerifyingKey<MlDsa65>,
    pub binding: [u8; 32],
}

/// Hybrid signature (both algorithms).
#[derive(Debug, Clone)]
pub struct HybridSignature {
    pub classical: EdSignature,
    pub pq: MlDsaSignature<MlDsa65>,
    pub binding: [u8; 32],
}

impl HybridKeypair {
    /// Generate a fresh hybrid keypair.
    pub fn generate() -> Self {
        let classical_sk = EdSigningKey::generate(&mut OsRng);
        let classical_pk = classical_sk.verifying_key();

        let pq_keypair = MlDsaKeypair::<MlDsa65>::generate(&mut OsRng);
        let pq_sk = pq_keypair.signing_key();
        let pq_pk = pq_keypair.verifying_key();

        let binding = hybrid_binding(classical_pk.as_bytes(), pq_pk.as_bytes());

        Self {
            classical_sk,
            classical_pk,
            pq_sk,
            pq_pk,
            binding,
        }
    }

    /// Sign a message with both algorithms (hybrid).
    pub fn sign(&self, message: &[u8]) -> HybridSignature {
        let mut payload = message.to_vec();
        payload.extend_from_slice(&self.binding);

        let classical = self.classical_sk.sign(&payload);
        let pq = self.pq_sk.sign(&payload);

        HybridSignature {
            classical,
            pq,
            binding: self.binding,
        }
    }

    /// Public key bytes for export.
    pub fn public_key_bytes(&self) -> (Vec<u8>, Vec<u8>) {
        (
            self.classical_pk.as_bytes().to_vec(),
            self.pq_pk.as_bytes().to_vec(),
        )
    }
}

/// Verify hybrid signature.
/// Returns true if both classical and PQ signatures are valid against the binding.
pub fn verify_hybrid(
    classical_pk: &EdVerifyingKey,
    pq_pk: &MlDsaVerifyingKey<MlDsa65>,
    message: &[u8],
    sig: &HybridSignature,
) -> bool {
    let expected_binding = hybrid_binding(classical_pk.as_bytes(), pq_pk.as_bytes());
    if expected_binding != sig.binding {
        return false;
    }

    let mut payload = message.to_vec();
    payload.extend_from_slice(&sig.binding);

    let classical_ok = classical_pk.verify(&payload, &sig.classical).is_ok();
    let pq_ok = pq_pk.verify(&payload, &sig.pq).is_ok();

    classical_ok && pq_ok
}

/// Verify only the classical half (useful during transition).
pub fn verify_classical(
    classical_pk: &EdVerifyingKey,
    message: &[u8],
    sig: &HybridSignature,
) -> bool {
    let mut payload = message.to_vec();
    payload.extend_from_slice(&sig.binding);
    classical_pk.verify(&payload, &sig.classical).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hybrid_roundtrip() {
        let kp = HybridKeypair::generate();
        let msg = b"Solana transaction protected against quantum computers";

        let sig = kp.sign(msg);

        assert!(verify_hybrid(&kp.classical_pk, &kp.pq_pk, msg, &sig));
        assert!(verify_classical(&kp.classical_pk, msg, &sig));
    }

    #[test]
    fn binding_mismatch_rejected() {
        let kp1 = HybridKeypair::generate();
        let kp2 = HybridKeypair::generate();
        let msg = b"test";

        let sig = kp1.sign(msg);

        assert!(!verify_hybrid(&kp1.classical_pk, &kp2.pq_pk, msg, &sig));
    }

    #[test]
    fn multiple_messages() {
        let kp = HybridKeypair::generate();
        for i in 0..5 {
            let msg = format!("message {}", i).into_bytes();
            let sig = kp.sign(&msg);
            assert!(verify_hybrid(&kp.classical_pk, &kp.pq_pk, &msg, &sig));
        }
    }

    #[test]
    fn empty_message() {
        let kp = HybridKeypair::generate();
        let msg = b"";
        let sig = kp.sign(msg);
        assert!(verify_hybrid(&kp.classical_pk, &kp.pq_pk, msg, &sig));
    }

    #[test]
    fn public_key_export() {
        let kp = HybridKeypair::generate();
        let (c, p) = kp.public_key_bytes();
        assert_eq!(c.len(), 32);
        assert!(!p.is_empty());
    }
}
