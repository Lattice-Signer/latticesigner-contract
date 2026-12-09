# OpenZeppelin smart accounts

`mldsa-verifier` implements the external `Verifier` interface of OpenZeppelin's `stellar-accounts`
(tested with 0.8.0), so an OpenZeppelin smart account can use an ML-DSA key as a signer.

## Why the key is registered first

`stellar-accounts` limits external `key_data` to 256 bytes. An ML-DSA public key is 1312 or 1952 bytes,
so the verifier stores keys itself and the account holds a 32-byte id:

```
key_id = sha256(kind || public_key)       # kind is one byte: 0 = ML-DSA-44, 1 = ML-DSA-65
```

## Steps

1. Deploy one `mldsa-verifier` (it has no admin and no constructor arguments). One instance can serve
   many accounts.
2. Call `register_key(kind, public_key)`. It returns `key_id`. Anyone may register a key; registering
   gives no rights by itself.
3. Add `Signer::External(verifier_address, key_id)` to a context rule of the smart account.
4. To authorize, sign the digest OpenZeppelin passes to verifiers with ML-DSA under the context
   `latticesigner:v1`. That digest is `sha256` over the XDR of
   `{account, signature_payload, context_rule_ids}`, not the raw authorization payload.

The SDK computes `key_id` with `verifierKeyId(level, publicKey)`.

## Tested

`integration/oz-account` builds a `stellar-accounts` 0.8.0 account as a separate Wasm (it depends on
`soroban-sdk` 28) and the tests drive a transfer through the verifier. The Wasm-loading tests need
stellar-cli 30 and run in CI.

## Limits

* The SDK does not yet build OpenZeppelin authorization entries; only the key id helper is provided.
* `verify` never returns `false`: an unknown key id (`UnknownKey`), a wrong length (`BadLength`) or an
  invalid signature traps, which fails the authorization.
