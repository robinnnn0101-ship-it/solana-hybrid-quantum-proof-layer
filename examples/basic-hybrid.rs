// Example: Full hybrid Ed25519 + ML-DSA-65 keypair and verification
//
// cargo run --example basic-hybrid  (after placing in examples/ and adjusting Cargo.toml)

use hybrid_sig::HybridKeypair;

fn main() {
    println!("Generating hybrid quantum-proof keypair (Ed25519 + ML-DSA-65)...");

    let kp = HybridKeypair::generate();
    let message = b"Transfer 1 SOL — protected against quantum computers";

    let sig = kp.sign(message);

    let valid = hybrid_sig::verify_hybrid(
        &kp.classical_pk,
        &kp.pq_pk,
        message,
        &sig,
    );

    println!("Hybrid verification: {}", if valid { "SUCCESS" } else { "FAILED" });
    println!("Binding: {:x?}", kp.binding);
}
