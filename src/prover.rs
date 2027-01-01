use num_bigint::BigInt;

use crate::utils::{challenge, mod_exp, random_scalar};
use crate::{Params, Proof};

pub struct Prover {
    params: Params,
    x: BigInt,
    y: BigInt,
}

impl Prover {
    pub fn new(params: Params, x: BigInt) -> Self {
        let y = mod_exp(&params.g, &x, &params.p);
        Self { params, x, y }
    }

    pub fn public_key(&self) -> &BigInt {
        &self.y
    }

    pub fn prove(&self) -> Proof {
        self.prove_with_nonce(&random_scalar(&self.params.q))
    }

    /// Deterministic core of `prove`. Reusing a nonce reveals the secret, so this stays private.
    fn prove_with_nonce(&self, r: &BigInt) -> Proof {
        let a = mod_exp(&self.params.g, r, &self.params.p);
        let c = challenge(&self.params, &self.y, &a);
        // Exponents live modulo the order of g (q), not modulo p.
        let z = (r + c * &self.x) % &self.params.q;
        Proof { a, z }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verifier::Verifier;

    #[test]
    fn every_secret_and_nonce_verifies() {
        let params = Params::toy();
        for x in 1..11 {
            let prover = Prover::new(params.clone(), BigInt::from(x));
            let verifier = Verifier::new(params.clone(), prover.public_key().clone());
            for r in 0..11 {
                let proof = prover.prove_with_nonce(&BigInt::from(r));
                assert!(verifier.verify(&proof), "x = {x}, r = {r}");
            }
        }
    }
}
