#!/usr/bin/env bash
# The whole check: rules hold, code is tidy, and the browser and a normal program make exactly the same world.
set -euo pipefail
cd "$(dirname "$0")"
cargo fmt --check
cargo clippy -q --release --workspace -- -D warnings
# Every group of tests is a program of its own, and three run side by side. One that fails prints what it said.
cargo test -q --release -p aimpire-core --no-run --message-format=json 2> /dev/null | grep -o '"executable":"[^"]*"' | cut -d'"' -f4 | sort -u \
  | xargs -P 3 -I{} sh -c 'said=$({} -q 2>&1) && echo "ok $(basename {})" || { echo "$said"; echo "FAILED {}"; exit 1; }'
cargo build -q --release -p aimpire-lab & cargo build -q --release -p aimpire-web --target wasm32-unknown-unknown --target-dir target & wait
# The last one lives through three days, so people try, learn and take from each other.
for run in "1 3000" "2 3000" "3 45000"; do
  seed=${run% *}; a=$(target/release/lab script $run); b=$(node page/same.mjs $run)
  [ "$a" = "$b" ] && echo "seed $seed: same world in the browser's version and outside it ($a)" || { echo "seed $seed DIFFERS: $a and $b"; exit 1; }
done
# Many lands for a minute each: a difference in the last digit shows on one land in twenty.
diff <(target/release/lab each 60 3000) <(node page/each.mjs 60 3000) && echo "60 lands nobody touched: the same in both versions"
node page/same.mjs 4 3000 target/browser.aim > /dev/null && target/release/lab replay target/browser.aim
