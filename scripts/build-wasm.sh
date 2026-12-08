#!/usr/bin/env bash
# Builds the contract Wasm files and the OpenZeppelin account fixture used by
# tests into tests/wasm/. soroban-sdk 30 needs stellar-cli 30 or newer; set
# STELLAR=/path/to/stellar to choose a binary.
set -euo pipefail
cd "$(dirname "$0")/.."

STELLAR="${STELLAR:-stellar}"

"$STELLAR" contract build --locked --package pq-account --out-dir tests/wasm
"$STELLAR" contract build --locked --package mldsa-verifier --out-dir tests/wasm
"$STELLAR" contract build --locked --manifest-path integration/oz-account/Cargo.toml --out-dir tests/wasm
ls -l tests/wasm
