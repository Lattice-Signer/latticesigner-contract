# How a post-quantum authorization works

## The flow

```mermaid
sequenceDiagram
  participant App as Wallet (SDK)
  participant RPC as Stellar RPC
  participant Acc as pq-account
  participant Host as Soroban host
  App->>RPC: simulate (recording mode)
  RPC-->>App: authorization entries for the account
  App->>App: payload = sha256(HashIdPreimageSorobanAuthorization)
  App->>App: ML-DSA sign(payload, context "latticesigner:v1")
  App->>RPC: simulate again with signed entries (enforcing)
  App->>RPC: send (fee payer signs the envelope with Ed25519)
  Host->>Acc: __check_auth(payload, Vec<PqSignature>, contexts)
  Acc->>Host: ml_dsa_65_verify(pk, payload, sig, context)
  Host-->>Acc: ok, or trap on a bad signature
```

## What is signed

Exactly the 32-byte `signature_payload` that Soroban passes to `__check_auth`. It is the SHA-256 of the
authorization preimage, which commits to the network, the nonce, the expiration ledger and the whole
invocation tree. So Soroban's nonce and expiration give replay protection, and a signature for one
call cannot authorize another.

Every signature uses the FIPS 204 context string `latticesigner:v1`, so a key used here cannot be
tricked into producing a valid signature for another protocol.

## Signer lifecycle in `pq-account`

```mermaid
stateDiagram-v2
  [*] --> Registered: __constructor (id 0) or add_signer (needs the account's auth)
  Registered --> Used: signs a payload; entry TTL extended
  Used --> Registered
  Registered --> Removed: remove_signer (needs the account's auth; not the last signer)
  Removed --> [*]
```

Public keys live in persistent storage keyed by a small id; only the id travels in each signature.
At most 8 signers. **Policy:** any one registered signer authorizes anything, including adding and
removing signers. There are no thresholds or hybrid rules yet (Wave issue).

## In an OpenZeppelin smart account

OpenZeppelin `stellar-accounts` 0.8.0 accepts `Signer::External(verifier, key_data)` with at most 256
bytes of key data, too small for an ML-DSA public key (1312 to 2592 bytes). `mldsa-verifier` stores
the key itself and uses `sha256(kind || public_key)` as `key_data`. OpenZeppelin signers sign
`sha256(AuthDigestPreimage { account, signature_payload, context_rule_ids })`, not the raw payload;
see [OpenZeppelin smart accounts](../guides/openzeppelin.md).
