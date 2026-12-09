# Setup, build and deploy

## Requirements

* Rust 1.91+ with `wasm32v1-none` (`rustup target add wasm32v1-none`)
* stellar-cli 30+ to build Wasm: `soroban-sdk` 30's build script refuses an older CLI. Native
  `cargo test` of the contract logic does not need it.
* Node 22+ for the SDK and the demo

## Contract repository

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
bash scripts/build-wasm.sh          # writes tests/wasm/*.wasm (needs stellar-cli 30+)
cargo test --workspace
```

Without the Wasm, the tests that load it fail; the native tests still run. On Windows with the GNU
toolchain set `CARGO_PROFILE_DEV_OPT_LEVEL=2` (otherwise the linker reports `export ordinal too large`).
`UPDATE_VECTORS=1 cargo test` rewrites `tests/vectors/mldsa.json`; copy it to the SDK afterwards.

## SDK and demo

```sh
(cd latticesigner-sdk && npm ci && npm run typecheck && npm run lint && npm test)
(cd latticesigner-demo && npm ci && npm run typecheck && npm run lint && npm test)
```

## CI

| Repository | Workflow | Jobs |
|---|---|---|
| latticesigner-contract | `ci` | `test` (fmt, clippy, Wasm build with stellar-cli 30.0.1, tests) |
| latticesigner-sdk | `ci` | `test` (Node 22 and 24) |
| latticesigner-demo | `ci` | `test`; `testnet` runs the full demo when dispatched manually |

## Deploy

See [Try it on testnet](../guides/testnet.md). Never deploy to mainnet: the code is not audited.
