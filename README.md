# Schnorr Sigma Protocol in Rust

A small, educational implementation of the Schnorr proof of knowledge, made non-interactive with the Fiat-Shamir heuristic.

> **Not for production use.** The parameters are tiny (`p = 23`), so the secret can be found by brute force, and the code is neither constant-time nor audited.

## What it proves

The prover convinces the verifier that it knows `x` such that `y = g^x mod p`, without sending `x`.

Here `g` generates a subgroup of prime order `q` modulo the prime `p`. The demo uses `p = 23`, `q = 11`, `g = 2`.

## Protocol

1. The prover picks a random `r` in `[0, q)` and computes `a = g^r mod p`.
2. The prover derives the challenge `c = H(p, q, g, y, a) mod q`.
3. The prover computes `z = r + c * x mod q` and sends the proof `(a, z)`.
4. The verifier recomputes `c` and checks that `g^z = a * y^c mod p`.

Two details matter:

- `z` is reduced modulo `q`, the order of `g`, and not modulo `p`.
- The verifier computes `c` itself. If it accepted a challenge from the prover, proofs could be forged without knowing `x`.

## Usage

```bash
cargo run
```

```text
Verification: true
```

Run the tests, which cover honest proofs, tampered proofs and a forgery attempt:

```bash
cargo test
```

## Layout

| File | Contents |
|---|---|
| `src/lib.rs` | Group parameters and proof type |
| `src/prover.rs` | Proof generation |
| `src/verifier.rs` | Proof verification |
| `src/utils.rs` | Challenge hash, random scalars, modular exponentiation |
| `tests/protocol.rs` | Protocol tests |
