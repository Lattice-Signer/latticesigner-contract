#!/usr/bin/env bash
# Deploys pq-account to testnet with one ML-DSA-65 signer.
#   PUBLIC_KEY_HEX=<3904 hex chars> [SOURCE=lattice-deployer] bash examples/deploy-testnet.sh
set -euo pipefail
cd "$(dirname "$0")/.."

STELLAR="${STELLAR:-stellar}"
SOURCE="${SOURCE:-lattice-deployer}"
NETWORK="${NETWORK:-testnet}"
: "${PUBLIC_KEY_HEX:?set PUBLIC_KEY_HEX to an ML-DSA-65 public key in hex}"

if [[ "$NETWORK" != "testnet" && "$NETWORK" != "futurenet" && "$NETWORK" != "local" ]]; then
  echo "refusing to deploy to '$NETWORK': testnet, futurenet or local only" >&2
  exit 1
fi

[[ -f tests/wasm/pq_account.wasm ]] || bash scripts/build-wasm.sh

"$STELLAR" contract deploy \
  --wasm tests/wasm/pq_account.wasm \
  --source-account "$SOURCE" \
  --network "$NETWORK" \
  -- --kind 1 --public_key "$PUBLIC_KEY_HEX"
