/**
 * Stronger client-side helpers for hybrid quantum-proof layer.
 * Binding computation matches the Rust domain separator.
 */

const DOMAIN = new TextEncoder().encode("VEXLORE-HYBRID-QP-SOLANA-v1");

/**
 * Compute SHA-256 binding (browser + Node compatible via Web Crypto).
 */
export async function computeBindingAsync(
  classicalPk: Uint8Array,
  pqPk: Uint8Array
): Promise<Uint8Array> {
  const data = new Uint8Array(DOMAIN.length + classicalPk.length + pqPk.length);
  data.set(DOMAIN, 0);
  data.set(classicalPk, DOMAIN.length);
  data.set(pqPk, DOMAIN.length + classicalPk.length);

  const hash = await crypto.subtle.digest("SHA-256", data);
  return new Uint8Array(hash);
}

/**
 * Synchronous fallback binding (for environments without subtle).
 * Uses a simple deterministic mix — replace with real SHA-256 in production.
 */
export function computeBindingSync(
  classicalPk: Uint8Array,
  pqPk: Uint8Array
): Uint8Array {
  const out = new Uint8Array(32);
  for (let i = 0; i < 32; i++) {
    out[i] = (classicalPk[i % classicalPk.length] ^ pqPk[i % pqPk.length] ^ DOMAIN[i % DOMAIN.length]) & 0xff;
  }
  return out;
}

export interface HybridPayload {
  message: Uint8Array;
  binding: Uint8Array;
  full: Uint8Array;
}

export function buildHybridPayload(
  message: Uint8Array,
  binding: Uint8Array
): HybridPayload {
  const full = new Uint8Array(message.length + binding.length);
  full.set(message, 0);
  full.set(binding, message.length);
  return { message, binding, full };
}
