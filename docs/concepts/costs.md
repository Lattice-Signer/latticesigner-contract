# Costs and sizes

ML-DSA keys and signatures are much larger than Ed25519 ones (32-byte key, 64-byte signature). That
size, not the verification itself, drives most of the cost.

## Sizes (FIPS 204)

| Parameter set | Public key | Signature | Supported here |
|---|---|---|---|
| ML-DSA-44 | 1312 bytes | 2420 bytes | yes (`SignerKind::MlDsa44 = 0`) |
| ML-DSA-65 | 1952 bytes | 3309 bytes | yes (`SignerKind::MlDsa65 = 1`) |
| ML-DSA-87 | 2592 bytes | 4627 bytes | no ([Wave issue 3](../wave-issues.md)) |

The public key is stored once in contract storage. The signature travels in every transaction the
account authorizes, inside the authorization entry, so it counts toward transaction size.

## Measured on testnet

From the web demo run on 2026-12-08 (protocol 30, simulated and then submitted):

| Step | Instructions | Fee charged |
|---|---|---|
| `add_signer` with an ML-DSA-44 key, authorized by an ML-DSA-65 signature | 4,214,205 | 1,658,576 stroops |
| 5 XLM payment from the account, authorized by the ML-DSA-44 signer | 2,615,133 | 20,741 stroops |

`add_signer` is expensive because it writes a new 1312-byte persistent entry and pays its rent. The
payment only reads the stored key, so it is close to an ordinary Soroban call: the ML-DSA check adds a
few million instructions out of the per-transaction limit of the network.

Transactions:
[`add_signer`](https://stellar.expert/explorer/testnet/tx/1ac4001d946f9e8207b8ba30cb994a2241d7e41552102907ed71327ba2a172ea),
[payment](https://stellar.expert/explorer/testnet/tx/32d0ecac3c9fa6825895a11ea8c6938e7fda8d589fc6cf6c9c671c9ce253e372).

## Measure your own

Cost-model constants are network settings and can change, so do not hard-code numbers. Simulate:

```ts
import { resourceEstimate } from "latticesigner-sdk";
const prepared = await prepareWithPqAuth({ /* ... */ });
console.log(resourceEstimate(prepared));
```

The demo's `npm run transfer` prints the same estimate. A table across key types and call shapes is
[Wave issue 4](../wave-issues.md).
