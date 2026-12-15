# Algorithm Agility

## Principle
Do not lock the protocol to a single post-quantum algorithm forever.

## Supported Paths

| Algorithm | Status | Use Case |
|-----------|--------|----------|
| ML-DSA-65 | Primary | Default hybrid signature |
| ML-DSA-87 | Optional | Higher security margin |
| SLH-DSA (SPHINCS+) | Optional | Hash-based, conservative |
| ML-KEM-768 | Planned | Hybrid encryption |

## Agility Mechanism

- Public key structure includes an algorithm identifier (1-byte enum)
- Binding hash includes the algorithm ID
- Verifiers can accept multiple algorithms during transition periods
- New algorithms can be added without breaking existing hybrid keys

This keeps the layer future-proof even if a specific lattice assumption is weakened.
