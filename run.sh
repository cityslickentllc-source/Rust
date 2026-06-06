#!/bin/sh
set -e
cd "$(dirname "$0")"

# Source Rust environment if rustup was installed and the cargo path is available.
if [ -f "$HOME/.cargo/env" ]; then
  # shellcheck source=/dev/null
  . "$HOME/.cargo/env"
fi

if ! command -v cargo >/dev/null 2>&1; then
  cat <<'EOF'
Error: cargo is not installed or not on PATH.
Install Rust with rustup: https://www.rust-lang.org/tools/install
Then source the Rust env and re-run this script with:
  . "$HOME/.cargo/env"
  sh run.sh
EOF
  exit 1
fi

echo "Building project..."
cargo build

echo "Running project..."
if [ -n "$PAYOUT_AMOUNT" ]; then
  CMD="cargo run -- --config bitcoin-config.toml --amount $PAYOUT_AMOUNT"
  if [ "${DRY_RUN:-false}" != "false" ]; then
    CMD="$CMD --dry-run"
  fi
  echo "$CMD"
  eval "$CMD"
else
  cargo run -- --config bitcoin-config.toml
fi
