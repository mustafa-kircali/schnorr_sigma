use num_bigint::BigInt;
use schnorr_sigma::{prover::Prover, utils::challenge, verifier::Verifier, Params, Proof};

fn setup() -> (Params, Prover, Verifier) {
    let params = Params::toy();
    let prover = Prover::new(params.clone(), BigInt::from(6));
    let verifier = Verifier::new(params.clone(), prover.public_key().clone());
    (params, prover, verifier)
}

#[test]
fn honest_proofs_always_verify() {
    let (_, prover, verifier) = setup();
    for _ in 0..200 {
        assert!(verifier.verify(&prover.prove()));
    }
}

#[test]
fn every_wrong_response_is_rejected() {
    let (params, prover, verifier) = setup();
    let proof = prover.prove();
    for delta in 1..11 {
        let z = (&proof.z + delta) % &params.q;
        assert!(!verifier.verify(&Proof {
            a: proof.a.clone(),
            z
        }));
    }
}

#[test]
fn out_of_range_values_are_rejected() {
    let (params, prover, verifier) = setup();
    let Proof { a, z } = prover.prove();
    assert!(!verifier.verify(&Proof {
        a: a.clone(),
        z: &z + &params.q
    }));
    assert!(!verifier.verify(&Proof {
        a: a.clone(),
        z: &z - &params.q
    }));
    assert!(!verifier.verify(&Proof {
        a: &a + &params.p,
        z: z.clone()
    }));
    assert!(!verifier.verify(&Proof {
        a: BigInt::from(0),
        z: z.clone()
    }));
    // 5 generates the full group modulo 23, so it is outside the order-11 subgroup.
    assert!(!verifier.verify(&Proof {
        a: BigInt::from(5),
        z
    }));
}

/// Choosing `c` and `z` first and solving for `a = g^z * y^(-c)` needs no secret.
/// The forgery may only pass if the chosen `c` happens to equal the real hash.
#[test]
fn forgery_with_a_chosen_challenge_is_rejected() {
    let (params, prover, verifier) = setup();
    let y = prover.public_key();
    let mut rejected = 0;
    for c in 0..11 {
        for z in 0..11 {
            let (c, z) = (BigInt::from(c), BigInt::from(z));
            let y_inv_c = y.modpow(&(&params.q - &c), &params.p);
            let a = (params.g.modpow(&z, &params.p) * y_inv_c) % &params.p;
            let hash_matches = challenge(&params, y, &a) == c;
            assert_eq!(verifier.verify(&Proof { a, z }), hash_matches);
            rejected += usize::from(!hash_matches);
        }
    }
    assert!(rejected > 0);
}
