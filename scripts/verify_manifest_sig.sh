#!/usr/bin/env bash
# Store spec A2: CI check - the published catalog signature must verify
# against the public key pinned in the app (core.rs LICENSE_PUBLIC_KEY).
# Skips cleanly while the manifest is still unsigned (owner decision
# pending: run sign_manifest.sh once to start enforcing).
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f addons/manifest.sig ] || { echo "no manifest.sig - skipped"; exit 0; }
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cargo run -q -p ara-licenses --bin ara-sign -- verify-manifest \
  f3a1af1e6bc23bd9a8617266fedc718aef5dacbb0f60a8be4eebb0a3cfc00fc8 \
  addons/manifest.json addons/manifest.sig
