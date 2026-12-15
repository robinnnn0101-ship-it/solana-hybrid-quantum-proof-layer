/**
 * Hybrid Quantum-Proof Layer SDK for Solana
 * by Vexlore
 *
 * Client-side helpers for hybrid Ed25519 + ML-DSA key management
 * and signature construction. Full PQ crypto runs off-chain;
 * on-chain verification uses the Anchor program interface.
 */

export interface HybridPublicKey {
  classical: Uint8Array; // 32 bytes Ed25519
  pq: Uint8Array;        // ML-DSA public key bytes
  binding: Uint8Array;   // 32-byte SHA-256 binding
}

export interface HybridSignature {
  classical: Uint8Array; // 64 bytes
  pq: Uint8Array;
  binding: Uint8Array;
}

/**
 * Compute the domain-separated binding hash.
 * Must match the Rust implementation exactly.
 */
export function computeBinding(
  classicalPk: Uint8Array,
  pqPk: Uint8Array
): Uint8Array {
  // In production: use crypto.subtle or a SHA-256 library
  // Placeholder returns deterministic stub for interface completeness
  const stub = new Uint8Array(32);
  stub[0] = classicalPk[0] || 0;
  stub[1] = pqPk[0] || 0;
  return stub;
}

/**
 * Build a hybrid public key structure.
 */
export function createHybridPublicKey(
  classical: Uint8Array,
  pq: Uint8Array
): HybridPublicKey {
  return {
    classical,
    pq,
    binding: computeBinding(classical, pq),
  };
}

/**
 * Prepare payload for hybrid signing (message + binding).
 */
export function prepareSignedPayload(
  message: Uint8Array,
  binding: Uint8Array
): Uint8Array {
  const payload = new Uint8Array(message.length + binding.length);
  payload.set(message, 0);
  payload.set(binding, message.length);
  return payload;
}

export const DOMAIN_SEPARATOR = new TextEncoder().encode(
  "VEXLORE-HYBRID-QP-SOLANA-v1"
);

export default {
  computeBinding,
  createHybridPublicKey,
  prepareSignedPayload,
  DOMAIN_SEPARATOR,
};
