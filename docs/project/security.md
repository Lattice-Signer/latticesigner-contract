# Security

The code has **not been audited**. Do not protect real funds with it.

Report a vulnerability privately through GitHub: the repository's *Security* tab, *Report a
vulnerability*. Do not open a public issue.

## Model

* Verification is the Soroban host's ML-DSA functions (CAP-0087); signing is `@noble/post-quantum`.
* Signatures cover the 32-byte authorization payload under the context string `latticesigner:v1`.
* Replay protection comes from Soroban authorization nonces and expiration ledgers.
* In `pq-account` every signer has full control. Keep keys as carefully as an Ed25519 master key.
* `mldsa-verifier` has no admin and cannot be upgraded.
* The fee payer and transaction envelope remain Ed25519.
