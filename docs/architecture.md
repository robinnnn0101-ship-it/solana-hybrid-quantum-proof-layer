# Architecture

## Layers

1. **Application Layer**
   - Wallets, dApps, programs that want quantum resistance

2. **Hybrid Quantum-Proof Layer** (this repository)
   - Key binding
   - Dual signature generation & verification
   - Policy engine (require classical, require PQ, require both)

3. **Cryptographic Primitives**
   - Ed25519 (current Solana)
   - ML-DSA-65 (NIST post-quantum)
   - Optional SLH-DSA for high-assurance scenarios

4. **Solana Runtime**
   - Existing signature verification continues to work
   - Optional on-chain verification of hybrid proofs via programs

## Design Goals

- **Compatibility first**: Existing tools and wallets keep working
- **Progressive enhancement**: Add PQ without hard forks
- **Explicit binding**: Prevents key substitution
- **Auditable**: Clear separation of concerns, minimal complexity

## Future Work

- Full ML-DSA integration (via `pqcrypto-dilithium` or pure Rust)
- Anchor program that verifies hybrid signatures
- Wallet adapter extensions
- Key rotation and migration guides
