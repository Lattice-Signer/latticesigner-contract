# Try it on testnet

Three ways, from least to most setup. All use throwaway keys.

## 1. Web page

```sh
cd latticesigner-demo
npm ci
npm run build:web
npm run serve:web          # http://localhost:4173
```

Press **Run demo**. The page creates a fee payer with Friendbot, deploys a `pq-account` with an
ML-DSA-65 signer, funds it, adds an ML-DSA-44 signer and pays 5 XLM with that signer. It shows each
transaction, the authorization tree and the resource estimate. Verified in a browser on 2026-12-08.

The web bundle needs the contract Wasm and the SDK built next to the demo (see the demo README).

## 2. Command line demo

```sh
cd latticesigner-demo
npm run demo               # or setup, deploy, fund, add-signer, transfer one at a time
```

State and throwaway secrets go to `.demo-state.json`, which is git-ignored.

## 3. Deploy script only

Needs stellar-cli and the `pq_account` Wasm in `tests/wasm/` (built with stellar-cli 30+).

```sh
stellar keys generate lattice-deployer --network testnet --fund
PUBLIC_KEY_HEX=<ML-DSA-65 public key, 3904 hex chars> bash examples/deploy-testnet.sh
stellar contract invoke --id <contract id> --network testnet --source-account lattice-deployer -- get_signer --id 0
```

The script refuses any network other than testnet, futurenet or local. Run on 2026-12-08: it deployed
`CB7CUYQAHC2EFC6PDHU4WTWTBJ5DR6FMXYFVA3RGZ6PXSIM7KKIYCRU2` and `get_signer` returned the key with kind 1.

## Clock

Transactions built by the SDK and the demo are bounded by ledger number (`validForLedgers`, default
60 ledgers), not by wall-clock time, so a computer clock behind the network does not make them expire.
