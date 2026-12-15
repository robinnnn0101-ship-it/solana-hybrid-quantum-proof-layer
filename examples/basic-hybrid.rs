// Example: Basic hybrid key binding and classical verification
//
// This demonstrates the core idea. Full PQ signing will be added
// once ML-DSA is wired in.

use hybrid_sig::*;

fn main() {
    let (sk, pk) = generate_classical_keypair();
    let pq_public_key_stub = [7u8; 32]; // real PQ public key goes here

    let message = b"Transfer 1 SOL with quantum resistance";

    let hybrid = sign_hybrid(&sk, &pk, &pq_public_key_stub, message);

    println!("Binding: {:x?}", hybrid.binding);
    println!("Classical verification: {}", verify_classical(&pk, message, &hybrid));
}
