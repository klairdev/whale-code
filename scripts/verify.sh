#!/usr/bin/env bash
set -Eeuo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_root"

cargo_bin=${CARGO:-cargo}
mode=${1:-full}

case "$mode" in
  fast|full|release) ;;
  *)
    echo "usage: scripts/verify.sh [fast|full|release]" >&2
    exit 2
    ;;
esac

run() {
  printf '\n==> '
  printf '%q ' "$@"
  printf '\n'
  "$@"
}

run "$cargo_bin" fmt --all -- --check
run "$cargo_bin" check -p xai-grok-pager-bin --locked
run "$cargo_bin" test -p whale-deepseek --locked
run "$cargo_bin" test -p whale-credentials --locked
run "$cargo_bin" test -p whale-orchestrator --locked
run "$cargo_bin" test -p xai-grok-tools --locked live_session_
run "$cargo_bin" test -p xai-grok-pager --locked 'slash::commands::'

if [[ "$mode" == full ]]; then
  # Several inherited terminal/UI fixtures share process-global state. Rust's
  # default (host-sized) test fan-out can starve their bounded worker pool, so
  # keep the exhaustive gate deterministic across small laptops and CI hosts.
  run "$cargo_bin" test --workspace --lib --locked -- --test-threads=1
fi

if [[ "$mode" != fast ]]; then
  run "$cargo_bin" test -p xai-grok-pager-bin --locked
  run "$cargo_bin" clippy -p xai-grok-pager-bin --all-targets --locked -- -D warnings
fi

run scripts/check-product-boundary.sh

if [[ "$mode" == release ]]; then
  run "$cargo_bin" build -p xai-grok-pager-bin --release --locked
fi

printf '\nWhale verification passed (%s).\n' "$mode"
