# TypeScript SDK

`latticesigner-sdk` 0.1.0, not yet on npm (install from a clone, see its README). Peer dependency
`@stellar/stellar-sdk` 17; Node 22+ or a browser bundler. Signing uses `@noble/post-quantum`.

| Export | Purpose |
|---|---|
| `generateSeed`, `keypairFromSeed(level, seed)`, `generateKeypair(level?)` | Keys (`ml-dsa-44` or `ml-dsa-65`, default 65) |
| `signPayload`, `verifyPayload` | ML-DSA over a 32-byte payload, context `latticesigner:v1` |
| `createSigner(keypair)`, `PqSigner` | Signer interface for in-memory, KMS or HSM keys |
| `authPayload(entry, options)` | The 32 bytes `__check_auth` receives |
| `signAuthEntry`, `signAccountEntries`, `entryAddress` | Fill authorization entry credentials |
| `encodeSignatures`, `encodeKind` | `ScVal` encoding of the contract types |
| `prepareWithPqAuth(params)` | Simulate, sign, re-simulate, assemble |
| `resourceEstimate(tx)` | Instructions, bytes, footprint, resource fee |
| `deployAccountOperation`, `addSignerOperation`, `removeSignerOperation`, `transferOperation` | Operation builders |
| `verifierKeyId(level, publicKey)` | Key id for `mldsa-verifier` |
| `LEVELS`, `CONTEXT`, `SEED_LENGTH` | Constants |

## `prepareWithPqAuth` validity

By default the transaction gets `ledgerBounds` up to the latest ledger plus `validForLedgers` (60) and
no time bound, and the authorization entries expire at the same ledger. Pass `timeoutSeconds` to use a
time bound instead; that relies on the local clock.
