# Security Properties

## Unforgeability (EUF-CMA)
No polynomial-time adversary can forge a hybrid signature on a new message without the private keys, even if one of the underlying algorithms is broken.

## Binding Integrity
An adversary cannot substitute one public key for another without detection. The domain-separated hash commits both keys.

## Forward Security of Rotation
A rotation signed by the old hybrid key cannot be forged later, even after the old classical key is compromised, because the PQ signature remains hard.

## Hybrid KEM Security
The encapsulated shared secret remains indistinguishable from random as long as at least one of the classical or post-quantum KEMs is secure.

## Algorithm Agility
The construction does not require a hard fork to introduce a new post-quantum algorithm. Verifiers can accept multiple algorithm identifiers during transition.

These properties are the foundation for long-term Solana security.
