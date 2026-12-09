# Contracts

The contract README has the full tables; this page is the short form.

## `pq-account`

| Function | Auth | Description |
|---|---|---|
| `__constructor(kind, public_key)` | deployer | Registers signer 0 |
| `add_signer(kind, public_key) -> u32` | the account | Registers a signer and returns its id |
| `remove_signer(id)` | the account | Removes a signer; never the last one |
| `get_signer(id) -> Option<Signer>` | none | Key and kind |
| `signer_ids() -> Vec<u32>` | none | Live ids |
| `__check_auth(payload, Vec<PqSignature>, contexts)` | host | Verifies each signature over `payload` with context `latticesigner:v1` |

Types: `SignerKind { MlDsa44 = 0, MlDsa65 = 1 }`,
`PqSignature { signer: SignerRef { id: u32, kind: SignerKind }, sig: Bytes }`. At most 8 signers.

Errors: `NoSignatures` 1, `UnknownSigner` 2, `KindMismatch` 3, `DuplicateSigner` 4, `BadLength` 5,
`TooManySigners` 6, `LastSigner` 7. A signature that does not verify traps in the host.

Storage: signers are persistent entries, extended to about 30 days whenever used.

## `mldsa-verifier`

| Function | Description |
|---|---|
| `register_key(kind, public_key) -> BytesN<32>` | Stores a key under `sha256(kind \|\| public_key)`; open to anyone |
| `get_key(key_id)` | Stored kind and key |
| `verify(hash, key_data, sig_data) -> bool` | OpenZeppelin `Verifier::verify` |
| `canonicalize_key(key_data)`, `batch_canonicalize_key(list)` | OpenZeppelin `Verifier` |

No admin, no upgrade function.

## Test vectors

`tests/vectors/mldsa.json`: seeds, keys, a payload, signatures and the expected `ScVal` XDR, shared
with the SDK. The seeds are public.
