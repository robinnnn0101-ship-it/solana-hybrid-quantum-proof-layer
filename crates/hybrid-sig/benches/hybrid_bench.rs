use hybrid_sig::{HybridKeypair, verify_hybrid};
use std::time::Instant;

fn main() {
    const N: usize = 10;

    println!("=== Hybrid Quantum-Proof Benchmarks (N={}) ===", N);

    let start = Instant::now();
    let kps: Vec<_> = (0..N).map(|_| HybridKeypair::generate()).collect();
    println!("Keygen: {:?}", start.elapsed());

    let msg = b"quantum resistant solana transaction payload";
    let start = Instant::now();
    let sigs: Vec<_> = kps.iter().map(|kp| kp.sign(msg)).collect();
    println!("Sign: {:?}", start.elapsed());

    let start = Instant::now();
    for (kp, sig) in kps.iter().zip(sigs.iter()) {
        assert!(verify_hybrid(&kp.classical_pk, &kp.pq_pk, msg, sig));
    }
    println!("Verify: {:?}", start.elapsed());
}
