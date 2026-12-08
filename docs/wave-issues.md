# Starter Wave backlog

Test command unless stated otherwise:
`bash scripts/build-wasm.sh && cargo test --workspace`

## 1. Hybrid policy: require Ed25519 and ML-DSA together (High, 200)

- **Context:** during migration teams want both a classic and a post-quantum
  signature.
- **Affected files:** contracts/pq-account/src/lib.rs, crates/lattice-mldsa/src/lib.rs, contracts/pq-account/tests/
- **Scope:** `contracts/pq-account`: an `Ed25519` signer kind and an account-level
  policy that requires at least one signature of each kind.
- **Hints:** `env.crypto().ed25519_verify`. Changing the policy must satisfy the
  current policy. Block removals that would make the policy unsatisfiable.
  Keep existing `SignerKind` discriminants.
- **Done:** tests for each accept/reject combination and for lock-out prevention;
  README policy section updated.

## 2. Threshold across signers (Medium, 150)

- **Context:** today any single signer controls the account.
- **Affected files:** contracts/pq-account/src/lib.rs, contracts/pq-account/tests/check_auth.rs
- **Scope:** `__check_auth`, plus `set_threshold` and `threshold` functions.
- **Hints:** reject a threshold above the signer count, both when setting it and
  when removing signers.
- **Done:** M-of-N tests with 2-of-3 and the removal guard.

## 3. ML-DSA-87 signer kind (Medium, 150)

- **Context:** some policies require security category 5.
- **Affected files:** crates/lattice-mldsa/src/lib.rs, tests/support/mod.rs, contracts/pq-account/tests/vectors.rs
- **Scope:** `crates/lattice-mldsa`, both contracts, test support, vectors.
- **Hints:** discriminant 2; 2592 and 4627 bytes. Check the transaction size and
  instruction cost of one authorization on testnet.
- **Done:** tests and a vector for ML-DSA-87; measured cost documented.

## 4. Publish measured resource costs (Medium, 150)

- **Context:** integrators need to know what a post-quantum authorization costs.
- **Affected files:** contracts/pq-account/tests/transfer.rs, docs/protocol-30-notes.md
- **Scope:** a test that registers the compiled Wasm and records
  `env.cost_estimate().resources()` for 44 and 65, and a table in the docs.
- **Hints:** start from `contracts/pq-account/tests/transfer.rs`; compare with an
  Ed25519 account.
- **Done:** table with method and versions; test passes.

## 5. Per-signer expiry (Medium, 150)

- **Context:** rotation is safer when old keys expire on their own.
- **Affected files:** contracts/pq-account/src/lib.rs, contracts/pq-account/tests/check_auth.rs
- **Scope:** optional `valid_until` ledger per signer.
- **Hints:** use `env.ledger().sequence()`; never allow the last non-expiring
  signer to be given an expiry. Document the storage migration impact.
- **Done:** tests before and after expiry.

## 6. Run NIST ACVP / Wycheproof vectors through the verifier (Trivial, 100)

- **Context:** extra assurance that wrapper code passes inputs correctly.
- **Affected files:** tests/vectors/, contracts/mldsa-verifier/tests/
- **Scope:** a small, license-attributed subset in `tests/vectors/` and a test
  calling the `env.crypto().ml_dsa_*_verify` functions with valid and
  invalid cases.
- **Done:** at least five cases per parameter set; source and license recorded.
- **Test:** `cargo test --workspace`
