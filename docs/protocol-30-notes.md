# Protocol 30 notes

Checked in December 2026 against CAP-0087, `soroban-sdk` 30.0.0 and
`stellar-accounts` 0.8.0.

## Host functions (CAP-0087, status Implemented)

`verify_sig_ml_dsa_44`, `verify_sig_ml_dsa_65`, `verify_sig_ml_dsa_87`.

- Argument order: `public_key, msg, signature, context`.
- Pure `ML-DSA.Verify` (FIPS 204 external interface, not pre-hash).
- `context`: 0 to 255 bytes.
- Return `Void`; trap with `Crypto/InvalidInput` on a bad length, a malformed
  signature or a failed verification.

| Set | Public key | Signature |
|---|---|---|
| ML-DSA-44 | 1312 | 2420 |
| ML-DSA-65 | 1952 | 3309 |
| ML-DSA-87 | 2592 | 4627 |

## Cost model

Each parameter set has three cost types: `MlDsaNNDecodeVerifyingKey`
(constant), `MlDsaNNDecodeSignature` (constant) and `VerifyMlDsaNNSig` (linear
in message plus context length). The CAP text says final calibration numbers are
TBD; the values in force are network configuration settings, so measure with
simulation instead of hard-coding them.

## Rust SDK

`soroban-sdk` 30.0.0 exposes `env.crypto().ml_dsa_44_verify`, `ml_dsa_65_verify`
and `ml_dsa_87_verify`, each taking
`(&BytesN<PK>, &Bytes message, &BytesN<SIG>, &Bytes context)`.

Building a Wasm contract with SDK 30 requires `stellar-cli` 30 or newer: the SDK
build script fails otherwise. Native `cargo test` does not need the CLI.

## Network availability

On 2026-12-06 a read-only `getNetwork` call reported protocol 30 on testnet,
futurenet and mainnet.

## OpenZeppelin smart accounts

`stellar-accounts` 0.8.0 lets an account register
`Signer::External(verifier, key_data)` and calls the verifier's `verify`,
`canonicalize_key` and `batch_canonicalize_key`.

- `key_data` is limited to 256 bytes (`MAX_EXTERNAL_KEY_SIZE`), so an ML-DSA
  public key cannot be passed directly. `mldsa-verifier` stores keys itself and
  uses `sha256(kind || public_key)` as `key_data`.
- The digest signers sign is `sha256` over the XDR of
  `{account, signature_payload, context_rule_ids}`, not the raw payload.
- `stellar-accounts` 0.8.0 depends on `soroban-sdk` 28, so the integration test
  builds it as a separate Wasm (`integration/oz-account`) and talks to it across
  the contract boundary.
