use num_bigint::{BigInt, Sign};
use rand::RngCore;
use sha2::{Digest, Sha256};

use crate::Params;

pub fn mod_exp(base: &BigInt, exp: &BigInt, modulus: &BigInt) -> BigInt {
    base.modpow(exp, modulus)
}

/// Fiat-Shamir challenge: `c = H(p, q, g, y, a) mod q`.
///
/// Each value is length-prefixed so that different inputs cannot encode to the same bytes.
pub fn challenge(params: &Params, y: &BigInt, a: &BigInt) -> BigInt {
    let mut hasher = Sha256::new();
    for value in [&params.p, &params.q, &params.g, y, a] {
        let bytes = value.to_bytes_be().1;
        hasher.update((bytes.len() as u64).to_be_bytes());
        hasher.update(&bytes);
    }
    BigInt::from_bytes_be(Sign::Plus, &hasher.finalize()) % &params.q
}

/// Random scalar in `[0, q)`. The 16 extra bytes make the modulo bias negligible.
pub fn random_scalar(q: &BigInt) -> BigInt {
    let mut bytes = vec![0u8; q.to_bytes_be().1.len() + 16];
    rand::rng().fill_bytes(&mut bytes);
    BigInt::from_bytes_be(Sign::Plus, &bytes) % q
}
