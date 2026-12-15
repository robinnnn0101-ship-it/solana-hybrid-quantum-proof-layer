//! Dedicated verification paths for hybrid signatures.

use super::*;
use ed25519_dalek::Verifier;

/// Strict verification: both signatures + binding must pass.
pub fn verify_strict(
    classical_pk: &ed25519_dalek::VerifyingKey,
    pq_pk: &ml_dsa::VerifyingKey<ml_dsa::MlDsa65>,
    message: &[u8],
    sig: &HybridSignature,
) -> Result<(), HybridError> {
    let expected = hybrid_binding(classical_pk.as_bytes(), pq_pk.as_bytes());
    if expected != sig.binding {
        return Err(HybridError::BindingMismatch);
    }

    let mut payload = message.to_vec();
    payload.extend_from_slice(&sig.binding);

    classical_pk
        .verify(&payload, &sig.classical)
        .map_err(|_| HybridError::ClassicalVerificationFailed)?;

    if !pq_pk.verify(&payload, &sig.pq).is_ok() {
        return Err(HybridError::PqVerificationFailed);
    }

    Ok(())
}

/// Relaxed verification: classical only (transition mode).
pub fn verify_relaxed(
    classical_pk: &ed25519_dalek::VerifyingKey,
    message: &[u8],
    sig: &HybridSignature,
) -> Result<(), HybridError> {
    let mut payload = message.to_vec();
    payload.extend_from_slice(&sig.binding);

    classical_pk
        .verify(&payload, &sig.classical)
        .map_err(|_| HybridError::ClassicalVerificationFailed)?;

    Ok(())
}
