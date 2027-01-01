use num_bigint::BigInt;
use schnorr_sigma::{prover::Prover, verifier::Verifier, Params};

fn main() {
    let params = Params::toy();
    let secret = BigInt::from(6);

    let prover = Prover::new(params.clone(), secret);
    let verifier = Verifier::new(params, prover.public_key().clone());

    let proof = prover.prove();
    println!("Verification: {}", verifier.verify(&proof));
}
