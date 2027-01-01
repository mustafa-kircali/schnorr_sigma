//! Educational, non-interactive Schnorr proof of knowledge.
//!
//! The default parameters are tiny and provide no real security.

pub mod prover;
pub mod utils;
pub mod verifier;

use num_bigint::BigInt;

/// Public group parameters: `g` generates a subgroup of prime order `q` modulo the prime `p`.
#[derive(Clone, Debug)]
pub struct Params {
    pub p: BigInt,
    pub q: BigInt,
    pub g: BigInt,
}

impl Params {
    /// Toy parameters: 2 has order 11 modulo 23.
    pub fn toy() -> Self {
        Self {
            p: BigInt::from(23),
            q: BigInt::from(11),
            g: BigInt::from(2),
        }
    }
}

/// A proof `(a, z)`. The challenge is not included: the verifier recomputes it.
#[derive(Clone, Debug)]
pub struct Proof {
    pub a: BigInt,
    pub z: BigInt,
}
