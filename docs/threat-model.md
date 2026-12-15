# Threat Model

## Adversaries

1. **Classical Network Adversary**
   - Can observe, delay, or replay messages today
   - Cannot break Ed25519

2. **Quantum Adversary (Future)**
   - Can run Shor's algorithm and break elliptic-curve discrete log
   - Can forge Ed25519 signatures
   - Cannot break NIST ML-DSA / SLH-DSA (under current cryptanalysis)

3. **Hybrid Adversary**
   - Controls some infrastructure
   - Attempts key substitution or binding attacks

## Security Goals

- **Unforgeability**: No adversary can produce a valid hybrid signature on a new message without the private keys.
- **Binding**: Public keys cannot be swapped without detection.
- **Forward Security**: Compromise of classical key does not allow forging future PQ-protected signatures.
- **Compatibility**: Existing Solana tools continue to work during transition.

## Out of Scope

- Side-channel attacks on specific implementations (to be addressed in reference code)
- Social engineering of users
- Consensus-level attacks on Solana itself

## Residual Risks

- If both classical and PQ algorithms are broken simultaneously (extremely unlikely given current understanding)
- Implementation bugs (mitigated by audits and tests)

This design gives **a new hope**: protocols can be secured against the quantum future without waiting for full ecosystem migration.
