# Hybrid Quantum-Proof Signature Scheme

## Overview

We define a hybrid signature that binds a classical Solana-compatible signature (Ed25519) with a post-quantum signature (NIST ML-DSA / Dilithium).

### Components

1. **Classical**: Ed25519 (Solana native)
2. **Post-Quantum**: ML-DSA-65 (Dilithium, NIST standard)
3. **Binding**: Hash of both public keys included in the signed message or as a commitment

### Key Generation

```
(sk_c, pk_c) ← Ed25519.KeyGen()
(sk_pq, pk_pq) ← ML-DSA.KeyGen()
pk_hybrid = Hash(pk_c || pk_pq || domain_separator)
```

### Signing

```
sig_c = Ed25519.Sign(sk_c, message || pk_hybrid)
sig_pq = ML-DSA.Sign(sk_pq, message || pk_hybrid)
sig_hybrid = (sig_c, sig_pq)
```

### Verification

Accept if **at least one** valid signature verifies against its corresponding public key **and** the binding hash matches (configurable strict mode requires both).

This ensures:
- Immediate compatibility with Solana
- Quantum resistance even if classical is broken
- Protection against key substitution

## Implementation Status

Core design complete. Reference implementation in `/crates` (Rust) and helpers in `/sdk`.
