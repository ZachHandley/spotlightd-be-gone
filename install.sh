#!/usr/bin/env bash
# Build spotlightd-be-gone and install the user-level resweep LaunchAgent.
# No root required.
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "spotlightd-be-gone is macOS-only (Spotlight)." >&2
  exit 1
fi

cd "$(dirname "$0")"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found. Install Rust from https://rustup.rs first." >&2
  exit 1
fi

echo "==> Building release binary"
cargo build --workspace --release

BIN="target/release/spotlightd-be-gone"

echo "==> Installing user LaunchAgent (no sudo)"
# The `install` subcommand copies the binary to ~/.local/bin, writes a default
# config if absent, installs the LaunchAgent, and loads it. It runs `resweep`
# on a schedule over the roots you've swept.
"$BIN" install

echo
echo "Installed. Useful commands:"
echo "  spotlightd-be-gone sweep ~/code        # exclude junk under ~/code, remember it"
echo "  spotlightd-be-gone sweep --dry-run .   # preview, write nothing"
echo "  spotlightd-be-gone resweep             # re-sweep all remembered roots"
echo "  spotlightd-be-gone status              # index state + remembered roots"
echo "  spotlightd-be-gone uninstall           # remove the LaunchAgent"
