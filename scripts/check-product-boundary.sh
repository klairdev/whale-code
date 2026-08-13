#!/usr/bin/env bash
set -Eeuo pipefail

repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$repo_root"

fail() {
  echo "product boundary check failed: $*" >&2
  exit 1
}

model_source=crates/whale/whale-deepseek/src
grep -R -q 'deepseek-v4-pro' "$model_source" || fail "V4 Pro is missing"
grep -R -q 'deepseek-v4-flash' "$model_source" || fail "V4 Flash is missing"
grep -R -q 'https://api.deepseek.com' "$model_source" || fail "direct endpoint pin is missing"

if grep -R -nE "(DEEPSEEK|OPENROUTER|OPENAI|ANTHROPIC|XAI)_API_KEY[[:space:]]*=[[:space:]]*['\"][A-Za-z0-9_-]{12,}" \
  --exclude-dir=.git --exclude-dir=target --exclude-dir=dist \
  --exclude=Cargo.lock --exclude='*.snap' . \
  | grep -Eiv '(your-|some-key|test|fake|example|placeholder)'; then
  fail "a credential-like literal is present"
fi

grep -q 'GROK_CHANGELOG_OFFLINE' crates/codegen/xai-grok-pager-bin/src/main.rs \
  || fail "startup does not force the inherited changelog feed offline"

if grep -R -nE 'https://api\.x\.ai|https://api\.openai\.com|https://api\.anthropic\.com' \
  crates/whale README.md docs/ARCHITECTURE.md docs/SECURITY-MODEL.md; then
  fail "a forbidden inference origin appears in Whale-owned surfaces"
fi

if [[ -n "${WHALE_BINARY:-}" ]]; then
  "$WHALE_BINARY" models >"${TMPDIR:-/tmp}/whale-models.$$"
  grep -q 'deepseek-v4-pro' "${TMPDIR:-/tmp}/whale-models.$$" || fail "binary model catalog omits V4 Pro"
  grep -q 'deepseek-v4-flash' "${TMPDIR:-/tmp}/whale-models.$$" || fail "binary model catalog omits V4 Flash"
  if grep -Eiq 'grok|claude|gemini|gpt' "${TMPDIR:-/tmp}/whale-models.$$"; then
    fail "binary model catalog exposes a non-DeepSeek family"
  fi
  rm -f "${TMPDIR:-/tmp}/whale-models.$$"
fi

echo "Whale product boundary is intact."
