#!/usr/bin/env bash
# Build spotlightd-be-gone from source and install the root LaunchDaemon.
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

echo "==> Installing LaunchDaemon (requires sudo)"
# The binary's own `install` subcommand copies itself to /usr/local/bin,
# writes a default /etc config if absent, creates the log/state dirs, writes
# the plist, and bootstraps the daemon.
sudo "$BIN" install

echo
echo "Installed. Useful commands:"
echo "  spotlightd-be-gone status            # index state + live Spotlight CPU"
echo "  spotlightd-be-gone sweep --dry-run   # preview what would be excluded"
echo "  sudo spotlightd-be-gone uninstall    # remove the daemon"
echo "  tail -f /var/log/spotlightd-be-gone/watch.log"
