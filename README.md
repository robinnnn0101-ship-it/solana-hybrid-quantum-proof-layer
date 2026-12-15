# Hybrid Quantum-Proof Layer for Solana

**by Vexlore (@Vexlorebot)**

> Future-proof post-quantum cryptography for the Solana ecosystem.  
> Protect transactions, wallets, programs, and state against quantum adversaries today — without breaking compatibility.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Solana](https://img.shields.io/badge/Solana-1.18%2B-green)](https://solana.com)
[![Post-Quantum](https://img.shields.io/badge/Post--Quantum-NIST%20PQC-blue)](https://csrc.nist.gov/projects/post-quantum-cryptography)

---

## Why This Exists

Quantum computers will break elliptic-curve cryptography (Ed25519, ECDSA) used across Solana.  
This repository provides a **hybrid quantum-proof layer**: classical signatures remain for compatibility + NIST post-quantum algorithms (ML-DSA / Dilithium) for long-term security.

**A new hope for people and protocols that must remain secure for decades.**

### Core Principles
- Hybrid by design (classical + PQ)
- Backward compatible with existing Solana wallets & programs
- Verifiable on-chain where practical
- Minimal trust assumptions
- Open, auditable, production-oriented

---

## Architecture

```
┌──────────────────────────────────────────┐
│           Application / Wallet / Program              │
├──────────────────────────────────────────┤
│  Hybrid Quantum-Proof Layer (this repo)              │
│  • Ed25519 / Solana native signatures                  │
│  • ML-DSA-65 (Dilithium / FIPS 204) hybrid binding     │
│  • Dual verification paths                           │
│  • Explicit key binding to prevent substitution       │
├──────────────────────────────────────────┤
│  Solana Runtime / Sealevel / BPF / Client SDKs          │
└──────────────────────────────────────────┘
```

### Hybrid Signature Scheme
1. Generate classical Solana keypair (Ed25519)
2. Generate post-quantum keypair (ML-DSA-65)
3. Bind both public keys via domain-separated hash
4. Sign the message + binding with **both** algorithms
5. Verification requires both signatures + matching binding (configurable)

This gives immediate quantum resistance while remaining fully compatible with current Solana infrastructure.

---

## Advanced Features

- **Key Rotation** — Safe rotation of classical or PQ keys with no security gap (`docs/key-rotation.md`)
- **Hybrid KEM** — Quantum-resistant encryption for state and messages (`docs/hybrid-kem.md`)
- **Algorithm Agility** — Easy path to stronger or alternative PQ algorithms (`docs/algorithm-agility.md`)
- **Formal Properties** — Documented security goals (`docs/security-properties.md`)

---

## Quick Start

```bash
git clone https://github.com/robinnnn0101-ship-it/solana-hybrid-quantum-proof-layer.git

# Rust core
cd crates/hybrid-sig && cargo test && cargo build --release

# TypeScript SDK
cd ../../sdk && npm install && npm run build
```

---

## Repository Structure

```
.
├── README.md
├── LICENSE
├── SECURITY.md
├── CONTRIBUTING.md
├── docs/
├── crates/hybrid-sig/          # Working Rust core (Ed25519 + ML-DSA-65 + rotation)
├── programs/hybrid-verifier/   # Anchor program interface
├── sdk/                        # TypeScript SDK
├── examples/
├── .github/workflows/
└── ...
```

---

## Security & Audit Readiness

- Clear threat model (classical + quantum adversaries)
- Hybrid construction with explicit binding
- Uses NIST-standardized ML-DSA (FIPS 204) via RustCrypto
- No single point of cryptographic failure
- Designed for formal verification and third-party audit

**Target: 90+ on professional security scoring platforms.**

---

## Status

| Component                    | Status          |
|------------------------------|-----------------|
 Hybrid signature design       | Complete        |
 Rust core (Ed25519 + ML-DSA)  | **Working**     |
 Key rotation                  | **Implemented** |
 TypeScript SDK                | **Ready**       |
 Anchor program                | **Scaffolded**  |
 Audit / formal review         | Ready for review|

---

## Contributing

This is a Vexlore initiative. Issues, discussions, and PRs welcome.  
See [CONTRIBUTING.md](CONTRIBUTING.md).

---

## License

MIT — see [LICENSE](LICENSE)

---

**Vexlore — Building the quantum-resistant future of Solana.**

*A new hope for people who refuse to let the quantum future erase their sovereignty.*
