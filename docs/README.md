# Lattice Signer

Lattice Signer lets a Soroban smart account require a post-quantum ML-DSA signature (NIST FIPS 204)
before it spends. It is three repositories:

| Repository | What it is |
|---|---|
| [latticesigner-contract](https://github.com/Lattice-Signer/latticesigner-contract) | `pq-account`, a minimal multi-signer account, and `mldsa-verifier`, a verifier for OpenZeppelin smart accounts. These docs live here |
| [latticesigner-sdk](https://github.com/Lattice-Signer/latticesigner-sdk) | TypeScript: keys, signing, authorization entries, transaction preparation |
| [latticesigner-demo](https://github.com/Lattice-Signer/latticesigner-demo) | Command line and web walk-through on testnet |

## Why now

Protocol 30 ("Bell", mainnet since 2026-11-23) added CAP-87: Soroban contracts can verify ML-DSA-44,
-65 and -87 signatures with host functions. Network transaction signatures stay Ed25519, so the
quantum-safe path today is a **contract account** that checks an ML-DSA signature in `__check_auth`.
SDF plans post-quantum signers for classic accounts in Q1 2027; contract accounts can opt in now.

The host gives the primitive. Lattice Signer adds what a wallet needs around it: a signer registry,
a verifier that fits OpenZeppelin smart accounts, and an SDK that builds the authorization entries.

## What it does not do

* It does not make classic `G...` accounts post-quantum, and the fee payer of each transaction still
  signs with Ed25519.
* It implements no cryptography: verification is the Soroban host's, signing is `@noble/post-quantum`.
* It is not audited. Testnet and local networks only.

## Status

Version 0.1.0, untagged. CI builds the Wasm with stellar-cli 30.0.1 and runs all tests. A full testnet
flow (deploy, add an ML-DSA-44 signer, pay with it) ran in CI on 2026-12-08; the payment is testnet
transaction `80b14c8f…6b7d` in ledger 6140030.
