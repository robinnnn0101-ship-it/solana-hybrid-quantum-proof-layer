use hybrid_sig::{HybridKeypair, verify_hybrid, hybrid_binding};

#[test]
fn end_to_end_hybrid() {
    let kp = HybridKeypair::generate();
    let messages = [
        b"transfer 1 SOL".as_slice(),
        b"update account data".as_slice(),
        b"".as_slice(),
        b"long message with multiple words and numbers 1234567890".as_slice(),
    ];

    for msg in messages {
        let sig = kp.sign(msg);
        assert!(verify_hybrid(&kp.classical_pk, &kp.pq_pk, msg, &sig));
        assert_eq!(sig.binding, kp.binding);
    }
}

#[test]
fn binding_is_deterministic() {
    let kp = HybridKeypair::generate();
    let b1 = hybrid_binding(kp.classical_pk.as_bytes(), kp.pq_pk.as_bytes());
    let b2 = hybrid_binding(kp.classical_pk.as_bytes(), kp.pq_pk.as_bytes());
    assert_eq!(b1, b2);
    assert_eq!(b1, kp.binding);
}

#[test]
fn different_keys_different_bindings() {
    let a = HybridKeypair::generate();
    let b = HybridKeypair::generate();
    assert_ne!(a.binding, b.binding);
}
