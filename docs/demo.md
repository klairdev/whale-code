# Whale CLI demo (v1.0.1)

A scripted, keyless walkthrough of the `whale` CLI. Every command below runs
without a DeepSeek API key; the only filesystem writes happen inside a
throwaway temp directory (and `whale init --dry-run` writes nothing at all by
design).

- **Watch it:** `asciinema play docs/demo.cast` — a recording of this exact
  walkthrough, captured from the release binary.
- **Run it live:** `bash scripts/demo.sh`.

## What the demo shows

1. `whale --version` and `whale version --json` — version identity and
   machine-readable metadata.
2. `whale --help` — the full command surface (excerpted).
3. `whale models` — the enforced DeepSeek catalog and the unauthenticated
   state.
4. `whale doctor` — a real terminal capability report.
5. `whale completions zsh` — generated shell completion code (excerpted).
6. `whale init --dry-run` — project scaffolding preview in a temp dir.
7. `whale inspect` — configuration discovery for that same temp dir.

## How this was recorded

`docs/demo.cast` is an asciinema v2 recording captured headlessly with the
repo's own PTY harness (`crates/codegen/xai-grok-pager-pty-harness`): a small
one-shot capture driver spawned the release binary in a real pseudo-terminal
with an isolated `$HOME`, fed the bytes through the harness's vt100 emulator,
and wrote a plain-text transcript plus a `.cast` file whose event timestamps
are the real PTY chunk arrival times. Nothing was re-typed or edited into the
recording.

The recording was made from release build `c682268` of the same source tree;
the shipped v1.0.1 binary reports its own (possibly later) source commit in
`whale version --json`. The `whale --help` excerpt below shows the shipped
binary's wording — the recording predates a one-word `sessions` help fix; all
other excerpts are verbatim from the capture.

The `$ whale ...` prompt lines you see in the cast are scripted echoes from
the session script that drives the recording (this is a scripted demo, not a
live typing session). **All program output in the recording is genuine output
of the release binary.** The excerpts below are taken from the per-command
transcripts of the same capture, made at a 100-column terminal size; long
outputs are trimmed with `...`.

## The walkthrough

### 1. Version

```console
$ whale --version
whale 1.0.1 (c682268)source
```

```console
$ whale version --json
{"currentVersion":"1.0.1 (c682268)","product":"whale","channel":"source"}
```

### 2. Help (excerpt)

`whale --help` prints about 200 lines at 100 columns.

```console
$ whale --help
DeepSeek-native agentic coding

Usage: whale [OPTIONS] [PROMPT] [COMMAND]

Arguments:
  [PROMPT]
          Initial prompt for the interactive session, e.g. `whale "fix the bug"` or `whale --worktre
e=feat "create this feature"`

Options:
      --agent <NAME>
          Agent name or definition file path

      --agents <JSON>
          Inline subagent definitions as JSON

      --allow <RULE>
          Permission allow rule (compat alias: --allowedTools)

      --always-approve
          Auto-approve all tool executions

  -c, --continue
          Continue the most recent session for the current working directory
...
      --system-prompt-override <PROMPT>
          Override the agent's system prompt (compat alias: --system-prompt)

      --thinking-effort <EFFORT>
          Native DeepSeek thinking intensity (low, high, or max)

          [aliases: --reasoning-effort]
          [possible values: low, high, max]

      --tools <TOOLS>
          Built-in tools to allow (comma-separated)

  -v, --version
          Print version
...
Commands:
  agent        Run Whale without the interactive UI
  audit        Audit architecture, security, reliability, and operability
  completions  Generate shell completion scripts (bash, zsh, fish, powershell, ...)
  dashboard    Open the Agent Dashboard view at startup
  doctor       Check terminal, clipboard, color, and input support without starting Whale
  du           Show what Whale home (~/.whale) uses on disk [aliases: disk-usage]
  export       Export a session transcript as Markdown
  help         Print this message or the help of the given subcommand(s)
  init         Initialize Whale project instructions and local configuration
  inspect      Show the configuration Whale discovers for this directory
  login        Configure DeepSeek API authentication
  logout       Remove locally stored DeepSeek credentials
  mcp          Manage MCP server configurations
  memory       Manage cross-session memory
  models       List available models and exit
  plugin       Manage plugins and marketplace sources
  review       Review code for correctness and maintainability
  run          Execute an engineering task autonomously
  sessions     List, search, or delete sessions
  swarm        Execute a task with a bounded parallel pod
  version      Print version information [aliases: v]
  worktree     Manage git worktrees
  wrap         Run any command with local clipboard support (OSC 52 → system clipboard)
```

### 3. Models

```console
$ whale models
You are not authenticated.

Default model: deepseek-v4-pro

Available models:
  * deepseek-v4-pro (default)
  - deepseek-v4-flash
```

### 4. Doctor

```console
$ whale doctor
Whale Doctor

Environment
  · terminal                     Unknown
  ? terminal version             unavailable
  · multiplexer                  None detected
  · ssh                          no
  · color                        truecolor
  · themes                       all
  · newline                      Alt+Enter (no Kitty keyboard protocol; Shift+Enter equals Enter)

Clipboard
  · native                       local (pbcopy)
  · tmux                         off
  · osc 52                       off
  · SSH wrap                     off
  · status                       confirmed

Voice
  · microphone                   MacBook Pro Microphone (48000 Hz, 1 ch, F32)

Findings
  i terminal.newline-fallback    Shift+Enter can't insert a newline because the keyboard protocol is
 unavailable
      Use Alt+Enter to insert a newline. If your terminal supports the Kitty keyboard protocol, enab
le it and restart Whale.

Checks not completed
  ? runtime.fullscreen-active    unavailable
  ? runtime.kitty-flags-pushed   unavailable

Needs a running session
  Some checks only run in Whale. Start Whale and run /doctor.

0 issues, 1 recommendation
```

### 5. Completions (excerpt)

`whale completions zsh` emits a roughly 3,800-line `compdef` script.

```console
$ whale completions zsh
#compdef whale

autoload -U is-at-least

_whale() {
    typeset -A opt_args
    typeset -a _arguments_options
    local ret=1

    if is-at-least 5.2; then
        _arguments_options=(-s -S -C)
    else
        _arguments_options=(-s -C)
    fi

    local context curcontext="$curcontext" state line
    _arguments "${_arguments_options[@]}" : \
'--cwd=[Working directory]:CWD:_files' \
'--leader-socket=[Use a custom leader socket path instead of the default \`~/.whale/leader.sock\`]:P
ATH:_files' \
'--debug-file=[Write debug logs to FILE]:FILE:_files' \
'*--allow=[Permission allow rule (compat alias\: --allowedTools)]:RULE:_default' \
'*--deny=[Permission deny rule (compat alias\: --disallowedTools)]:RULE:_default' \
'(--prompt-json --prompt-file)-p+[Single-turn prompt. Prints the response to stdout and exits]:PROMP
T:_default' \
...
```

### 6. Project scaffolding (dry run)

```console
$ mkdir -p demo-project && cd demo-project
$ whale init --dry-run
Whale would initialize /private/tmp/whale-demo/demo-project
  create   WHALE.md
  create   .whale/config.toml
  create   .whale/agents/reviewer.md
  create   .whale/agents/test.md
  create   .whale/agents/security.md
```

### 7. Inspect

```console
$ whale inspect

  Environment
  └ Version: 1.0.1 [unknown]
  └ CWD: /private/tmp/whale-demo/demo-project
  └ Project trusted: yes

  Project Instructions (0)
  └ (none)

  Permissions
  └ Source: (none)
  └ 0 loaded, 0 skipped

  Login Policy
  └ disable_api_key_auth: (unset)
  └ force_login_team_uuid: (none)
  └ api_key_auth_disabled: false

  Skills (0)
  └ (none)

  Agents (6)
  └ general-purpose  builtin
  └ explore          builtin
  └ plan             builtin
  └ whale-reviewer   builtin
  └ whale-test       builtin
  └ whale-security   builtin

  Plugins (0)
  └ (none)

  Marketplaces (0)
  └ (none)

  MCP Servers (0)
  └ (none) — see `grok mcp add --help`

  LSP Servers (0)
  └ (none)

  Hooks (0)
  └ (none)

  Config Sources
  └ User: /private/tmp/whale-demo/rel-home/.whale/config.toml
  └ Project: (none)
...
```

### 8. Live inference (skipped here)

The demo is keyless. If `DEEPSEEK_API_KEY` is set in the environment,
`scripts/demo.sh` additionally runs one small real inference task:

```console
$ whale run "add a hello-world section to README.md and report the filename"
```

On this machine the key is not set, so the demo ends at step 7.

## Replaying live

```sh
bash scripts/demo.sh
```

`scripts/demo.sh` resolves the binary in this order: `$WHALE`, then
`$PWD/target/release/whale` — and exits with a helpful error if neither
exists. It runs the exact keyless sequence above against an isolated
throwaway `WHALE_HOME` (so it always shows the clean, keyless state and never
touches your real `~/.whale`), truncating long outputs with an explicit
`... (truncated: N of M lines)` marker.

## Re-capturing the recording

The cast was produced headlessly (the capture machine has no TTY, so
`asciinema rec` cannot record here) with the repo's own PTY harness,
`crates/codegen/xai-grok-pager-pty-harness`. A small one-shot capture driver
(built temporarily for this capture and removed afterwards; the committed tree
ships only the recording and its replay script) spawns the release binary in a
real pseudo-terminal with an isolated `$HOME`, feeds the output through the
harness's vt100 emulator, and writes a full plain-text transcript plus an
asciinema v2 cast whose event timestamps are the real PTY chunk arrival
times. The driver was run once per command for
the transcripts above, and once more with a POSIX session script that echoes
the `$ ...` prompt lines and runs the sequence, producing `docs/demo.cast`.

From a real terminal, the same walkthrough can be re-recorded with asciinema:

```sh
asciinema rec docs/demo.cast -c "scripts/demo.sh"
```

Note: `scripts/demo.sh` truncates long outputs, so an asciinema re-capture
records the abbreviated walkthrough, not the byte-for-byte transcript shown
above.
