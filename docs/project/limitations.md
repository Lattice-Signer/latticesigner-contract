# Limitations and roadmap

## Today

* One signature from any registered signer authorizes everything, including signer changes. No
  thresholds, spend limits, expiry or hybrid Ed25519 + ML-DSA rule.
* ML-DSA-44 and ML-DSA-65 only; no ML-DSA-87.
* Only the account's authorization is post-quantum. The fee payer and the envelope use Ed25519.
* The SDK builds `pq-account` authorizations; for OpenZeppelin accounts it only computes the key id.
* The SDK is not on npm and nothing is tagged yet.
* Not audited.

## Related projects

* `kalepail/pq-wallet-tour`: a browser tour of a single-key ML-DSA-65 wallet contract.
* `SoundnessLabs/stellar-pq`: Falcon-512 signatures for Soroban smart accounts.

Lattice Signer provides drop-in pieces: a deployable account, an OpenZeppelin verifier and an SDK
with shared test vectors.

## Roadmap

The [Wave issues](../wave-issues.md) list the next steps: hybrid policy, thresholds, ML-DSA-87,
published cost tables, per-signer expiry and external test vectors.
