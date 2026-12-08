# latticesigner-contract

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
- **Not yet verified:** the Wasm build, the tests that load Wasm
  (`pq-account/tests/transfer.rs`: token transfer and replay rejection;
  `mldsa-verifier/tests/oz_account.rs`: OpenZeppelin account) and
  `examples/deploy-testnet.sh`. They need `stellar-cli` 30, which was not
  available on the development machine. CI installs it with
  `stellar/stellar-cli@v30.0.1`; until a CI run passes, treat them as unverified.
- Nothing has been deployed to a public network.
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

## Contributing and license

See [CONTRIBUTING.md](CONTRIBUTING.md) and the backlog in
[docs/wave-issues.md](docs/wave-issues.md). Apache-2.0.
