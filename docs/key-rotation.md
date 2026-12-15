# Hybrid Key Rotation Protocol

## Goal
Rotate either the classical or post-quantum key (or both) without losing quantum resistance or creating a window of vulnerability.

## Protocol

1. Generate new hybrid keypair (`kp_new`)
2. Sign a rotation statement with the **old** hybrid key:
   ```
   message = DOMAIN_ROTATE || old_binding || new_binding || timestamp || nonce
   sig_old = old_keypair.sign(message)
   ```
3. Publish the statement + both public keys on-chain or via signed announcement
4. Verifiers accept the new key only after seeing a valid rotation signature from the old key
5. Optional: dual-sign for a grace period (both old and new accepted)

## Security Properties

- **No gap**: Old key remains valid until rotation is confirmed
- **Binding preserved**: New binding is committed under the old hybrid signature
- **Quantum safe**: Rotation itself is protected by the PQ signature of the old key
- **Replay protection**: Nonce + timestamp

## Implementation Notes

See `crates/hybrid-sig/src/rotation.rs` (to be added) for reference code.
