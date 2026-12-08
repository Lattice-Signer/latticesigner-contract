# Security policy

This code has **not been audited**. Do not use it to protect real funds.

## Reporting a vulnerability

Report privately through GitHub: *Security* tab, *Report a vulnerability*. Do not
open a public issue. Maintainers aim to acknowledge within a week.

## Model and limits

- Verification uses the Soroban host's ML-DSA functions (CAP-0087).
- Replay protection comes from Soroban authorization nonces and expiration.
- In `pq-account` every signer has full control of the account.
- Post-quantum coverage applies to the account's authorization only. The
  transaction envelope and the fee payer still use Ed25519.
- `mldsa-verifier` has no admin and no upgrade path.
