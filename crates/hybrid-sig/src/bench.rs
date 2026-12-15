//! Micro-benchmarks for hybrid key generation and signing.
//! Run with: cargo bench (requires criterion or just time it manually)

use super::*;
use std::time::Instant;

pub fn benchmark_hybrid_operations(iterations: usize) {
    let start = Instant::now();
    let mut keypairs = Vec::with_capacity(iterations);
    for _ in 0..iterations {
        keypairs.push(HybridKeypair::generate());
    }
    let keygen_time = start.elapsed();

    let msg = b"benchmark message for hybrid quantum-proof signature";
    let start = Instant::now();
    let mut sigs = Vec::with_capacity(iterations);
    for kp in &keypairs {
        sigs.push(kp.sign(msg));
    }
    let sign_time = start.elapsed();

    let start = Instant::now();
    for (kp, sig) in keypairs.iter().zip(sigs.iter()) {
        assert!(verify_hybrid(&kp.classical_pk, &kp.pq_pk, msg, sig));
    }
    let verify_time = start.elapsed();

    println!("Iterations: {}", iterations);
    println!("Keygen: {:?}", keygen_time);
    println!("Sign: {:?}", sign_time);
    println!("Verify: {:?}", verify_time);
}
