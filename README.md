# latticesigner-contract

**Documentation:** <https://joseph-6.gitbook.io/lattice-signer-documentation/>

Soroban contracts that let a Stellar smart account authorize with **ML-DSA**
(FIPS 204) signatures, using the Protocol 30 host functions.

> Not audited. Testnet and local networks only.

## Why it matters for Stellar

Protocol 30 gives contracts the ML-DSA verification primitive (CAP-0087).
Classic accounts stay Ed25519, so contract accounts are where a team can opt in
to quantum-safe signatures. These contracts are the drop-in piece: an account
you can deploy as is, and a verifier for OpenZeppelin smart accounts.

| Contract | Use it when |
|---|---|
| `contracts/pq-account` | You want a minimal standalone account controlled only by ML-DSA keys |
| `contracts/mldsa-verifier` | You already use OpenZeppelin Stellar smart accounts and want an ML-DSA external signer |

Related repositories: `latticesigner-sdk` (TypeScript client) and
`latticesigner-demo` (testnet walk-through).

## Status and current limitations

- **Tested natively** (Soroban `testutils`): `pq-account` authorization and signer
  management, the shared vectors, and `mldsa-verifier` key registration and
  verification.
- **Tested in CI** with `stellar-cli` 30: the Wasm build and the tests that load
  it (token transfer and replay rejection, OpenZeppelin account).
- **Deployed on testnet** by [the demo run](https://github.com/Lattice-Signer/latticesigner-demo/actions/runs/48034233906) on 2026-12-08:
  [`pq-account`](https://stellar.expert/explorer/testnet/contract/CDS6OFPYXWWGJANQKE23EOX7KBMGJGMNMP7V6PUNT5LXRGUREPXTYX4O).
- **`examples/deploy-testnet.sh` run** on 2026-12-08 with a fresh ML-DSA-65 key: deployed
  [`CB7CUYQA…CRU2`](https://stellar.expert/explorer/testnet/contract/CB7CUYQAHC2EFC6PDHU4WTWTBJ5DR6FMXYFVA3RGZ6PXSIM7KKIYCRU2),
  and `get_signer --id 0` returned that key with kind 1.
- One signature from any registered signer is enough: no thresholds, hybrid
  Ed25519 + ML-DSA rule or ML-DSA-87.

## Install

Requirements: Rust 1.91+ with the `wasm32v1-none` target and `stellar-cli` 30+
(`soroban-sdk` 30 refuses to build a Wasm with an older CLI).

```sh
rustup target add wasm32v1-none
cargo install --locked stellar-cli@30.0.1
```

## Quick start

```sh
bash scripts/build-wasm.sh      # writes tests/wasm/*.wasm
cargo test --workspace
```

On Windows with the GNU toolchain, set `CARGO_PROFILE_DEV_OPT_LEVEL=2` before
`cargo test`; without it the linker stops with `export ordinal too large`.

Deploy an account to testnet. `PUBLIC_KEY_HEX` is your ML-DSA-65 public key in
hex (create one with the SDK; the contract never sees the secret key):

```sh
stellar keys generate lattice-deployer --network testnet --fund
PUBLIC_KEY_HEX=... bash examples/deploy-testnet.sh
```

## Reference

### `pq-account`

| Function | Auth | Description |
|---|---|---|
| `__constructor(kind, public_key)` | deployer | Registers the first signer as id 0 |
| `add_signer(kind, public_key) -> u32` | the account | Registers a signer, returns its id |
| `remove_signer(id)` | the account | Removes a signer; the last one cannot be removed |
| `get_signer(id) -> Option<Signer>` | none | Public key and kind |
| `signer_ids() -> Vec<u32>` | none | Live signer ids |
| `__check_auth(payload, Vec<PqSignature>, contexts)` | host | Verifies signatures |

`SignerKind`: `MlDsa44 = 0`, `MlDsa65 = 1`.
`PqSignature { signer: SignerRef { id: u32, kind }, sig: Bytes }`.

**Policy:** any one registered signer authorizes anything, including signer
changes. There are no thresholds, spend limits or hybrid rules yet.

| Error | Code | Meaning |
|---|---|---|
| `NoSignatures` | 1 | Empty signature list |
| `UnknownSigner` | 2 | Id not registered |
| `KindMismatch` | 3 | Kind differs from the registered signer |
| `DuplicateSigner` | 4 | Same id twice |
| `BadLength` | 5 | Wrong key or signature length |
| `TooManySigners` | 6 | More than 8 signers |
| `LastSigner` | 7 | Would leave the account without a signer |

An invalid signature makes the host trap, so it surfaces as a host error rather
than one of these codes.

### `mldsa-verifier`

| Function | Description |
|---|---|
| `register_key(kind, public_key) -> BytesN<32>` | Stores a key; id is `sha256(kind \|\| public_key)`. Open to anyone |
| `get_key(key_id)` | Returns the stored key |
| `verify(hash, key_data, sig_data) -> bool` | OpenZeppelin `Verifier::verify` |
| `canonicalize_key(key_data)` / `batch_canonicalize_key(list)` | OpenZeppelin `Verifier` |

Register the key first, then add `Signer::External(verifier, key_id)` to the
smart account. Details in [docs/protocol-30-notes.md](docs/protocol-30-notes.md).

## Configuration

| Name | Where | Meaning |
|---|---|---|
| `STELLAR` | `scripts/build-wasm.sh` | Path to a stellar-cli 30+ binary |
| `UPDATE_VECTORS` | vectors test | Rewrite `tests/vectors/mldsa.json` |
| `PUBLIC_KEY_HEX` | example | ML-DSA-65 public key to deploy with |
| `SOURCE` / `NETWORK` | example | CLI identity (default `lattice-deployer`) and network (default `testnet`) |

Storage entries are extended to about 30 days when used. An idle account must be
extended or restored by its owner.

## Test vectors

`tests/vectors/mldsa.json` holds seeds, keys, an authorization payload,
signatures and the expected `ScVal` XDR. `latticesigner-sdk` tests against a copy,
so both sides agree byte for byte. The seeds are public: never use them.

## Compatibility

| | Version |
|---|---|
| Stellar protocol | 30 or later |
| `soroban-sdk` | 30.0.0 |
| `stellar-cli` | 30.0.1 |
| `stellar-accounts` (verifier integration test) | 0.8.0 |
| Test signer (`ml-dsa`, not in the Wasm) | 0.1.2 |

## Security

No cryptography is implemented here; verification is done by the Soroban host.
Signatures cover exactly the 32-byte authorization payload under the context
`latticesigner:v1`. See [SECURITY.md](SECURITY.md).

## Related projects

- [kalepail/pq-wallet-tour](https://github.com/kalepail/pq-wallet-tour): a browser tour of a
  single-key ML-DSA-65 wallet contract on testnet.
- [SoundnessLabs/stellar-pq](https://github.com/SoundnessLabs/stellar-pq): a Falcon-512 smart
  account and verifier.

Lattice Signer provides an ML-DSA verifier for OpenZeppelin smart accounts, a multi-signer account
and a typed SDK with shared test vectors.

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md) and the backlog in
[docs/wave-issues.md](docs/wave-issues.md). Apache-2.0.

## Maintainers

| GitHub |
| --- |
| [ndyugwu](https://github.com/ndyugwu) |

## Contributors

[![Contributors](https://contrib.rocks/image?repo=Lattice-Signer/latticesigner-contract)](https://github.com/Lattice-Signer/latticesigner-contract/graphs/contributors)
