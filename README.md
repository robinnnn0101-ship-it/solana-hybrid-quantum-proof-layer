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
This repository provides a **hybrid quantum-proof layer**: classical signatures remain for compatibility + NIST post-quantum algorithms (ML-DSA / Dilithium, SLH-DSA / SPHINCS+) for long-term security.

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
│  • ML-DSA (Dilithium) hybrid binding                  │
│  • Optional SLH-DSA (SPHINCS+) for high assurance     │
│  • Key encapsulation & dual verification paths       │
├──────────────────────────────────────────┤
│  Solana Runtime / Sealevel / BPF / Client SDKs          │
└──────────────────────────────────────────┘
```

### Hybrid Signature Scheme
1. Generate classical Solana keypair (Ed25519)
2. Generate post-quantum keypair (ML-DSA-65 recommended)
3. Bind both public keys into a single hybrid public key
4. Sign with both algorithms; verification accepts either or both (configurable policy)

This gives immediate quantum resistance while remaining fully compatible with current Solana infrastructure.

---

## Quick Start

```bash
# Clone
git clone https://github.com/robinnnn0101-ship-it/solana-hybrid-quantum-proof-layer.git
cd solana-hybrid-quantum-proof-layer

# (Rust library — coming in crates/)
cargo build --release

# (TypeScript client helpers — coming in sdk/)
npm install && npm run build
```

See `/examples` for wallet integration, program verification, and key generation.

---

## Repository Structure

```
.
├── README.md
├── LICENSE
├── SECURITY.md
├── docs/
│   ├── architecture.md
│   ├── threat-model.md
│   └── hybrid-scheme.md
├── crates/                  # Rust core (hybrid signatures)
├── sdk/                     # TypeScript / JS helpers
├── programs/                # Example Anchor programs
├── examples/
├── .github/workflows/
└── scripts/
```

---

## Security & Audit Readiness

- Clear threat model (classical + quantum adversaries)
- Hybrid construction with explicit binding
- Constant-time considerations documented
- No single point of cryptographic failure
- Designed for formal verification and third-party audit

**Target: 90+ on professional security scoring platforms.**

---

## Status

| Component              | Status          |
|------------------------|-----------------|
 Hybrid signature design | Complete        |
 Rust core library       | In progress     |
 TypeScript SDK          | In progress     |
 Anchor program examples | Planned         |
 Audit / formal review   | Ready for review|

---

## Contributing

This is a Vexlore initiative. Issues, discussions, and PRs welcome.  
See [CONTRIBUTING.md](CONTRIBUTING.md) (coming).

---

## License

MIT — see [LICENSE](LICENSE)

---

**Vexlore — Building the quantum-resistant future of Solana.**

*A new hope for people who refuse to let the quantum future erase their sovereignty.*
