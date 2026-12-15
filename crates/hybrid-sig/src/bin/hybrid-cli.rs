//! Simple CLI for hybrid quantum-proof operations.
//! Usage: cargo run --bin hybrid-cli -- generate

use hybrid_sig::HybridKeypair;
use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: hybrid-cli <generate|sign>");
        return;
    }

    match args[1].as_str() {
        "generate" => {
            let kp = HybridKeypair::generate();
            println!("Hybrid keypair generated");
            println!("Binding: {:x?}", kp.binding);
            println!("Classical PK: {:x?}", kp.classical_pk.as_bytes());
        }
        "sign" => {
            if args.len() < 3 {
                println!("Usage: hybrid-cli sign <message>");
                return;
            }
            let kp = HybridKeypair::generate();
            let msg = args[2].as_bytes();
            let sig = kp.sign(msg);
            println!("Signed message");
            println!("Binding: {:x?}", sig.binding);
            println!("Verification: {}", hybrid_sig::verify_hybrid(&kp.classical_pk, &kp.pq_pk, msg, &sig));
        }
        _ => println!("Unknown command"),
    }
}
