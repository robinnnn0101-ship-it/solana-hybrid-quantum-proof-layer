# Hybrid Key Encapsulation Mechanism (KEM)

## Purpose
Encrypt data (account state, private messages, off-chain payloads) so it remains secure against both classical and quantum adversaries.

## Construction

1. Classical: X25519 or ECDH over the Solana key
2. Post-quantum: ML-KEM-768 (NIST FIPS 203 / Kyber)
3. Hybrid shared secret:
   ```
   ss = KDF( classical_ss || pq_ss || binding || domain )
   ```

## Properties

- Even if one algorithm is broken, the shared secret remains secure
- Compatible with existing Solana keypairs for the classical half
- Suitable for encrypting sensitive on-chain metadata or off-chain storage

## Status

Design complete. Reference implementation planned alongside the signature layer.
