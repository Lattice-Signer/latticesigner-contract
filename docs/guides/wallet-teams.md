# Wallet and custody teams

This guide is for a team that wants its users' funds held by an account that needs an ML-DSA signature.

## Pick a contract

* **`pq-account`**: a standalone account. Every registered ML-DSA signer has full control. Use it to
  try the model or for a custody vault you control end to end.
* **`mldsa-verifier`** with an OpenZeppelin smart account: keep OpenZeppelin context rules and policies
  (spend limits, thresholds) and add ML-DSA as one signer. See [OpenZeppelin smart accounts](openzeppelin.md).

## Flow

1. Generate a key with the SDK (`generateKeypair("ml-dsa-65")`) or in your HSM or KMS. The contract only
   ever sees the public key.
2. Deploy the account with that public key (`deployAccountOperation`, or
   [`examples/deploy-testnet.sh`](testnet.md)).
3. For each payment, build the contract call, then call `prepareWithPqAuth` with a `PqSigner`. It
   simulates, signs the authorization payload of every entry the account must authorize, simulates
   again with the signatures in place, and assembles the transaction.
4. The fee payer (any `G...` account) signs the envelope with Ed25519 and submits.

## Keys in an HSM or KMS

`PqSigner` is an interface: `{ level, publicKey, sign(payload) }`. Implement `sign` with your device.
It receives the 32-byte authorization payload and must sign it with ML-DSA using the context string
`latticesigner:v1`. Check your device against `tests/vectors/mldsa.json` before going further.

## Rotation and recovery

* Rotate: `add_signer` (signed by the old key), then `remove_signer` for the old id (signed by the new key).
* The contract refuses to remove its last signer (`LastSigner`, code 7). Keep at least two signers if
  losing one key must not lock the account.
* There is no recovery path beyond the registered signers.

## Things to tell your users

* Only the account's authorization is post-quantum. The fee payer and the transaction envelope still use
  Ed25519, and any classic account the funds come from is unchanged.
* Not audited. Testnet only for now.
