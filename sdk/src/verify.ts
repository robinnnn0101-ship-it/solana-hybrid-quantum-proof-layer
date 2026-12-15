/**
 * Client-side verification helpers.
 * Full PQ verification is typically done server-side or via WASM.
 * These helpers structure the checks and binding validation.
 */

import { VerificationResult, HybridSignatureInfo, HybridKeypairInfo } from "./types";
import { computeBindingSync } from "./crypto";

export function checkBinding(
  key: HybridKeypairInfo,
  sig: HybridSignatureInfo
): boolean {
  const expected = computeBindingSync(key.classicalPublicKey, key.pqPublicKey);
  if (expected.length !== sig.binding.length) return false;
  for (let i = 0; i < expected.length; i++) {
    if (expected[i] !== sig.binding[i]) return false;
  }
  return true;
}

export function structureVerification(
  key: HybridKeypairInfo,
  sig: HybridSignatureInfo,
  classicalOk: boolean,
  pqOk: boolean
): VerificationResult {
  const bindingMatch = checkBinding(key, sig);
  const valid = bindingMatch && classicalOk && pqOk;
  return {
    valid,
    bindingMatch,
    classicalValid: classicalOk,
    pqValid: pqOk,
    error: valid ? undefined : "verification failed",
  };
}
