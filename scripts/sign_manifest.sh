#!/usr/bin/env bash
# Signs the add-on catalog with the owner's EXISTING license private key
# (the same key that signs license codes; it never enters this repo).
# Usage: scripts/sign_manifest.sh <path-to-private-key-hex-file>
set -euo pipefail
cd "$(dirname "$0")/.."
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
cargo run -q -p ara-licenses --bin ara-sign -- sign-manifest "$1" addons/manifest.json addons/manifest.sig
echo "commit addons/manifest.sig with the manifest"
