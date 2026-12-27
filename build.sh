#!/usr/bin/env bash
# Builds the component, checks and tests the package and packs rack-maker.zip (without tests).
set -euo pipefail
cd "$(dirname "$0")"
CLI="${SOLIDCRAFT_CLI:-solidcraft-cli}"
(cd crate && cargo test --quiet && cargo build --release --target wasm32-unknown-unknown)
wasm-tools component new crate/target/wasm32-unknown-unknown/release/rack_maker.wasm -o rack-maker/rack-maker.wasm
"$CLI" plugin check rack-maker
"$CLI" plugin test rack-maker --require-cases
SOLIDCRAFT_CLI="$CLI" node scripts/check-reuse.mjs rack-maker
rm -f rack-maker.zip
(cd rack-maker && zip -rq ../rack-maker.zip plugin.json rack-maker.wasm icons choices)
echo "done: rack-maker.zip"
