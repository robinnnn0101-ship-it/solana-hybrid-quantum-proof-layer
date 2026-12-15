/**
 * Hybrid Quantum-Proof Layer SDK for Solana
 * by Vexlore
 */

export {
  computeBindingAsync,
  computeBindingSync,
  buildHybridPayload,
  type HybridPayload,
} from "./crypto";

export {
  AlgorithmId,
  type HybridKeypairInfo,
  type HybridSignatureInfo,
  type VerificationResult,
  type RotationStatement,
} from "./types";

export { checkBinding, structureVerification } from "./verify";

export interface HybridPublicKey {
  classical: Uint8Array;
  pq: Uint8Array;
  binding: Uint8Array;
}

export function createHybridPublicKey(
  classical: Uint8Array,
  pq: Uint8Array,
  binding: Uint8Array
): HybridPublicKey {
  return { classical, pq, binding };
}

export const DOMAIN_SEPARATOR = new TextEncoder().encode(
  "VEXLORE-HYBRID-QP-SOLANA-v1"
);
