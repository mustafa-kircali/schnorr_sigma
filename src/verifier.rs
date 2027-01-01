use num_bigint::BigInt;
use num_traits::{One, Zero};

use crate::utils::{challenge, mod_exp};
use crate::{Params, Proof};

pub struct Verifier {
    params: Params,
    y: BigInt,
}

impl Verifier {
    pub fn new(params: Params, y: BigInt) -> Self {
        Self { params, y }
    }

    pub fn verify(&self, proof: &Proof) -> bool {
        let Params { p, q, g } = &self.params;

        if !self.in_subgroup(&self.y) || !self.in_subgroup(&proof.a) {
            return false;
        }
        if proof.z < BigInt::zero() || &proof.z >= q {
            return false;
        }

        // Recompute the challenge; trusting one sent by the prover would allow forgeries.
        let c = challenge(&self.params, &self.y, &proof.a);
        mod_exp(g, &proof.z, p) == (&proof.a * mod_exp(&self.y, &c, p)) % p
    }

    fn in_subgroup(&self, value: &BigInt) -> bool {
        value > &BigInt::zero()
            && value < &self.params.p
            && mod_exp(value, &self.params.q, &self.params.p).is_one()
    }
}
