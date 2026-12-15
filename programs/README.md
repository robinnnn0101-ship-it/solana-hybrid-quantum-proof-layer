# Anchor Programs

## hybrid-verifier

On-chain instruction interface for hybrid signature verification.

- Validates classical Ed25519 half + binding hash
- Emits events for indexing
- Full ML-DSA verification is recommended off-chain (compute limits)
- Ready for extension with custom verification logic

Deploy with Anchor CLI once the program ID is updated.
