#!/bin/bash
set -e
. "$HOME/.cargo/env"

# Build the game
cd game
wasm-pack build --target web --out-name game --out-dir ../web/src/lib/game --no-typescript

echo "Build successful! Assets copied to web/src/lib/game"
