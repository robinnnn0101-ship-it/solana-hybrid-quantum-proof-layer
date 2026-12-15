//! Core types for the hybrid quantum-proof layer.

use ed25519_dalek::{SigningKey, VerifyingKey, Signature};
use ml_dsa::{MlDsa65, SigningKey as PqSigningKey, VerifyingKey as PqVerifyingKey, Signature as PqSignature};

/// Algorithm identifier for agility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlgorithmId {
    Ed25519 = 1,
    MlDsa65 = 2,
    MlDsa87 = 3,
    SlhDsa = 4,
}

/// Hybrid public key with algorithm tags.
#[derive(Debug, Clone)]
pub struct HybridPublicKey {
    pub classical_alg: AlgorithmId,
    pub classical: VerifyingKey,
    pub pq_alg: AlgorithmId,
    pub pq: PqVerifyingKey<MlDsa65>,
    pub binding: [u8; 32],
}

/// Hybrid secret key.
#[derive(Debug)]
pub struct HybridSecretKey {
    pub classical: SigningKey,
    pub pq: PqSigningKey<MlDsa65>,
}

/// Full hybrid signature with algorithm tags.
#[derive(Debug, Clone)]
pub struct TaggedHybridSignature {
    pub classical_alg: AlgorithmId,
    pub classical: Signature,
    pub pq_alg: AlgorithmId,
    pub pq: PqSignature<MlDsa65>,
    pub binding: [u8; 32],
}
