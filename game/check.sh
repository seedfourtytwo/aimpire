#!/usr/bin/env bash
# The whole check: rules hold, code is tidy, and the browser and a normal program make exactly the same world.
set -euo pipefail
cd "$(dirname "$0")"
cargo fmt --check
cargo clippy -q --release --workspace -- -D warnings
cargo test -q -p aimpire-core
cargo build -q --release -p aimpire-lab & cargo build -q --release -p aimpire-web --target wasm32-unknown-unknown --target-dir target & wait
for seed in 1 2 3; do
  a=$(target/release/lab script $seed 3000); b=$(node page/same.mjs $seed 3000)
  [ "$a" = "$b" ] && echo "seed $seed: same world in the browser's version and outside it ($a)" || { echo "seed $seed DIFFERS: $a and $b"; exit 1; }
done
node page/same.mjs 4 3000 target/browser.aim > /dev/null && target/release/lab replay target/browser.aim
