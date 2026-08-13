#!/usr/bin/env bash
# Scripted walkthrough of the whale CLI for the public v1.0.1 release.
#
# Keyless only: every command here runs without a DeepSeek API key. The
# walkthrough runs against an isolated throwaway WHALE_HOME (temp dir) so it
# always shows the clean, keyless state — it never reads or writes your real
# ~/.whale — and `whale init --dry-run` itself writes nothing by design.
#
# Binary resolution order:
#   1. $WHALE (explicit override)
#   2. $PWD/target/release/whale (a local release build)
#   3. The shared CI release build at
#      /Users/hamzahaltaei/.whale/worktrees/outputs-whale-code/work/target/release/whale
# Anything else exits with a helpful error.
set -euo pipefail

readonly DEMO_SHARED_BINARY="/Users/hamzahaltaei/.whale/worktrees/outputs-whale-code/work/target/release/whale"

resolve_whale() {
    if [ -n "${WHALE:-}" ]; then
        if [ -x "$WHALE" ]; then
            printf '%s\n' "$WHALE"
            return 0
        fi
        printf 'error: $WHALE is set to %s but that path is not an executable file\n' "$WHALE" >&2
        exit 1
    fi
    if [ -x "$PWD/target/release/whale" ]; then
        printf '%s\n' "$PWD/target/release/whale"
        return 0
    fi
    if [ -x "$DEMO_SHARED_BINARY" ]; then
        printf '%s\n' "$DEMO_SHARED_BINARY"
        return 0
    fi
    cat >&2 <<'EOF'
error: could not find the whale binary. Fix any of these and re-run:
  - export WHALE=/path/to/whale
  - build it in this repo:  cargo build -p xai-grok-pager-bin --release --locked
    (lands at $PWD/target/release/whale)
  - run scripts/verify.sh release, which ends with a release build
EOF
    exit 1
}

# Show the first N lines of a command's real output, then a truncation marker.
# Capturing to a temp file (instead of piping to head) avoids SIGPIPE panics
# and races for long outputs; the marker line is the only line this script
# adds to any output.
show_head() {
    local lines="$1"
    shift
    local output
    output="$("$@" 2>&1)"
    local tmp
    tmp="$(mktemp)"
    printf '%s\n' "$output" > "$tmp"
    head -n "$lines" "$tmp"
    local total
    total="$(wc -l < "$tmp" | tr -d ' ')"
    rm -f "$tmp"
    if [ "$total" -gt "$lines" ]; then
        printf '... (truncated: %s of %s lines)\n' "$lines" "$total"
    fi
}

WHALE_BIN="$(resolve_whale)"
echo "== whale demo (using $WHALE_BIN) =="

# Isolated whale state + scratch project dir, removed on exit.
DEMO_HOME="$(mktemp -d)"
DEMO_DIR="$(mktemp -d)"
trap 'rm -rf "$DEMO_HOME" "$DEMO_DIR"' EXIT
export HOME="$DEMO_HOME"
export WHALE_HOME="$DEMO_HOME/.whale"

# The commands below never read stdin; redirect it so the walkthrough also
# works when stdin is a closed pipe instead of a terminal.
run_whale() { "$WHALE_BIN" "$@" </dev/null; }

echo

echo '$ whale --version'
run_whale --version
echo

echo '$ whale version --json'
run_whale version --json
echo

echo '$ whale --help   (excerpt)'
show_head 42 run_whale --help
echo

echo '$ whale models'
run_whale models
echo

echo '$ whale doctor   (excerpt)'
show_head 60 run_whale doctor
echo

echo '$ whale completions zsh   (excerpt)'
show_head 30 run_whale completions zsh
echo

cd "$DEMO_DIR"

echo "\$ whale init --dry-run   (in $DEMO_DIR)"
run_whale init --dry-run
echo

echo "\$ whale inspect   (in $DEMO_DIR)"
run_whale inspect
echo

if [ -n "${DEEPSEEK_API_KEY:-}" ]; then
    echo '$ whale run "add a hello-world section to README.md and report the filename"'
    run_whale run "add a hello-world section to README.md and report the filename"
else
    echo '(skipping live inference demo: DEEPSEEK_API_KEY is not set)'
fi
