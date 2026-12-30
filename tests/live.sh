#!/usr/bin/env bash
# The tests with real nodes, which find each other on this computer and can't reach anybody else. RATSPEAK is the directory
# with ratspeakd and ratspeakctl: $(nix build --no-link --print-out-paths .#ratspeak)/bin
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
: "${RATSPEAK:?the directory with ratspeakd and ratspeakctl}"
cd "$here/../rust-lib/core"
cargo test --locked --test live --no-run
exec "$here/offline.sh" cargo test --locked --offline --test live -- --ignored "$@"
