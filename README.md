# Whale Code

<p align="center">
  <img src="assets/whale-code-hero.png" alt="Whale Code terminal interface" width="100%">
</p>

<p align="center">
  <strong>DeepSeek with hands.</strong><br>
  A DeepSeek-native coding agent for the terminal.
</p>

Whale Code explores repositories, edits files, runs commands, manages isolated
Git worktrees, uses MCP servers and plugins, delegates bounded specialist
agents, and verifies its work through an interactive TUI or headless CLI.

It is intentionally **DeepSeek-only**: the model catalog, request shape,
thinking controls, context policy, orchestration, and recovery behavior are
designed for DeepSeek rather than retrofitted from a generic multi-model agent.

## Start here

```sh
# Build from source
cargo install dotslash --locked --version 0.5.7
cargo build -p xai-grok-pager-bin --release --locked
install -m 0755 target/release/whale ~/.local/bin/whale

# Authenticate, then give Whale a real engineering task
whale login
whale run "inspect this repository and propose the next safe change"
```

See [Installation](docs/INSTALL.md) for platform-specific build steps.

## Why Whale

- **Native DeepSeek reasoning.** Sends DeepSeek's `thinking` object, exposes
  `low`, `high`, and `max` reasoning effort, and preserves
  `reasoning_content` across tool-call turns.
- **Bounded multi-agent work.** `run`, `review`, `audit`, and `swarm` missions
  use specialist roles and isolated worktrees, with hard limits on agents,
  turns, permissions, and sandbox access.
- **Terminal-first and scriptable.** Use the full-screen TUI, a minimal native
  scrollback renderer, or headless text, JSON, JSONL, ACP, and server modes.
- **Extensible without surrendering control.** Supports MCP, Agent Skills,
  plugins, hooks, and custom agents. Marketplace installs require commit-SHA
  pins by default.
- **Local by default.** Project state stays in `.whale/`; user state stays in
  `~/.whale/`; API keys are read from `DEEPSEEK_API_KEY` or the OS credential
  vault and never written to config or session files.
- **No inherited xAI cloud paths.** xAI authentication, billing, sharing,
  telemetry, managed model refresh, automatic updates, and hosted search are
  disabled in this distribution.

Whale Code began from the public Grok Build harness, then replaced its provider
assumptions with a fail-closed DeepSeek policy. See
[Fork origin](#fork-origin) for the exact provenance and scope.

## Product contract

- **DeepSeek only.** The runtime accepts `deepseek-v4-pro` and
  `deepseek-v4-flash`; every other model family is rejected.
- **Direct by default.** Inference is pinned to
  `https://api.deepseek.com`. OpenCode and OpenRouter route identities are
  reserved but fail closed until their DeepSeek conformance suites pass.
- **Native thinking.** Whale sends DeepSeek's `thinking` object and native
  `low`, `high`, or `max` reasoning effort, and preserves
  `reasoning_content` across tool-call turns.
- **Bounded autonomy.** Permission rules, sandbox profiles, total-agent caps,
  parallel-agent caps, turn limits, and read-only review modes are runtime
  boundaries rather than prompt suggestions.
- **Local ownership.** Project state lives under `.whale/`; user state lives
  under `~/.whale/`. API keys are read from `DEEPSEEK_API_KEY` or the
  operating-system credential vault and are never written to config or session
  files.
- **No inherited cloud dependency.** xAI authentication, billing, sharing,
  telemetry upload, managed model refresh, and automatic updates are disabled
  in this distribution. The inherited hosted-search tool is also disabled;
  direct URL fetch and user-configured MCP tools remain available.

## Install

### Prebuilt binaries

Prebuilt archives will be published through
[GitHub Releases](https://github.com/klairdev/whale-code/releases): `.tar.gz`
on macOS and Linux, `.zip` on Windows, each with a SHA-256 checksum. Until
then, build from source below.

### Build from source

Requirements:

- Rust 1.94.0, pinned by [`rust-toolchain.toml`](rust-toolchain.toml)
- [DotSlash](https://dotslash-cli.com) for the hermetic `bin/protoc`, or a
  system `protoc`

```sh
cargo install dotslash --locked --version 0.5.7
cargo build -p xai-grok-pager-bin --release --locked
install -m 0755 target/release/whale ~/.local/bin/whale
```

There is no `cargo install` route for Whale itself — only DotSlash is
installed that way. The package retains inherited internal crate names so
upstream security fixes remain reviewable; the built executable is named
`whale`.

## Usage

### Authenticate

```sh
whale login
```

`whale login` verifies the key against DeepSeek, then stores it in Keychain,
Windows Credential Manager, or the Linux secret service. For CI and ephemeral
shells:

```sh
export DEEPSEEK_API_KEY='...'
```

### Run missions

`whale` opens the interactive session. The first-class mission commands are:

- `whale run "<task>"` — complete and verify an engineering task
- `whale review [target]` — independent read-only review; add `--fix` to apply
  validated fixes
- `whale audit [target]` — security, reliability, and architecture audit; add
  `--fix` to apply validated fixes
- `whale swarm "<task>"` — run a bounded parallel pod

```sh
whale
whale run "repair the parser and verify the fix"
whale review
whale audit
whale swarm "migrate the service and prove behavior parity"
```

Select adaptive orchestration explicitly when needed:

```sh
whale --effort low
whale --effort medium
whale --effort high
whale --effort leviathan
```

`auto` is the default. It starts with the smallest useful topology and keeps
hard Leviathan ceilings in reserve. An in-session `/effort` can narrow the
active scheduler but cannot raise the hard ceiling chosen at launch.

| Effort | Default topology | DeepSeek profile |
|---|---|---|
| low | one focused agent | V4 Flash, high thinking |
| medium | primary + independent reviewer | V4 Pro, high thinking |
| high | planner, parallel builders, test + review | V4 Pro, max thinking |
| leviathan | bounded specialist pod + critics + synthesis | V4 Pro, max thinking |

DeepSeek's native reasoning effort is a separate wire-level control:
`--thinking-effort low|high|max` (also accepted as `--reasoning-effort`).

## Key features

### Terminal UX

- fullscreen TUI with the Abyss theme, plus a native-scrollback minimal
  renderer
- headless text, JSON, and JSONL output, and a local
  `whale agent stdio|serve` interface

### Missions & orchestration

- first-class `run`, `review`, `audit`, and `swarm` missions
- deterministic adaptive effort with hard caps on parallel/total agents,
  model, thinking, and turns
- specialist role topology (planner, researcher, builders, reviewer, test,
  security) with isolated Git worktrees

### Tools & Git

- file read, search, patch, and create with protected-path approval
- shell execution, background tasks, and cancellation
- Git status, diffs, checkpoints, and worktrees
- automatic build, test, lint, review, and security loops
- durable sessions with branching, rewind, compaction, and project memory

### Extensions

- MCP tools, resources, prompts, and OAuth with permission-aware connectors
- Agent Skills, plugins, hooks, and custom agents
- marketplace installs require commit-SHA pins by default

### Safety & privacy

- permission rules and sandbox profiles
- review and audit run read-only by runtime policy
- DeepSeek keys come only from `DEEPSEEK_API_KEY` or the OS credential vault
- no xAI authentication, billing, telemetry, or update paths in this
  distribution

### Reproducible releases

- 5-platform CI with SHA-256 manifests and GitHub/Sigstore provenance
  attestations

## What ships

- repository discovery and instruction loading
- file read, search, patch, create, and protected-path approval
- shell execution, background processes, task tracking, and cancellation
- Git status, diffs, checkpoints, worktrees, and isolated parallel builders
- automatic build, test, lint, review, security, and verification loops
- interactive fullscreen and native-scrollback terminal renderers
- headless text, JSON, JSONL, ACP stdio, and server modes
- sessions, branching, rewind, compaction, durable goals, and project memory
- MCP tools, resources, prompts, OAuth, and permission-aware connectors
- Agent Skills, plugins, hooks, custom agents, and marketplace allowlists
- adaptive DeepSeek effort routing and bounded multi-agent orchestration
- reproducible release packaging, checksums, and build-provenance attestations

## Core commands

```text
whale                     Open the interactive coding session
whale init                Create native project instructions and specialists
whale run <task>          Complete and verify an engineering task
whale review [target]     Read-only review; add --fix to apply validated fixes
whale audit [target]      Security, reliability, and architecture audit
whale swarm <task>        Run a bounded parallel pod
whale doctor              Diagnose terminal and local runtime support
whale models              Show the enforced DeepSeek catalog
whale sessions            List, search, or delete durable sessions
whale mcp                 Manage MCP servers
whale plugin              Manage plugins and explicit marketplace sources
whale worktree            Manage isolated Git worktrees
whale completions <shell> Generate shell completion scripts
```

Resume a session with `whale --resume [<session-id-or-title>]` or
`whale --continue` (the most recent session for the current directory);
`whale sessions` itself only lists, searches, and deletes.

Inside a session, type `/` to discover context-aware commands. Important
workflows include `/plan`, `/model`, `/thinking`, `/effort`,
`/compact`, `/context`, `/tasks`, `/skills`,
`/plugins`, `/mcps`, `/run`, `/review`, `/audit`, and `/swarm`.

See the bundled [user guide](crates/codegen/xai-grok-pager/docs/user-guide/README.md)
for the complete reference.

## Configuration

```toml
# ~/.whale/config.toml or .whale/config.toml
[models]
default = "deepseek-v4-pro"
default_reasoning_effort = "high"

[ui]
theme = "abyss"
screen_mode = "fullscreen"
permission_mode = "ask"

[marketplace]
require_sha = true
```

Instruction files are read in this precedence order:

1. `WHALE.md`
2. `WHALE.local.md`
3. `AGENTS.md` (with `AGENT.md` / `Agents.md` variants)
4. optional `CLAUDE.md` compatibility (enabled by default)

Project state lives in `.whale/config.toml`, `.whale/skills/`,
`.whale/agents/`, and `.whale/rules/`. User state lives in `~/.whale/`,
overridable with `WHALE_HOME`. Existing Agent Skills, MCP configuration, and
common Claude-compatible plugin layouts can be imported without making Claude
a supported inference provider.

Environment variables:

- `DEEPSEEK_API_KEY` — API key for CI and ephemeral shells
- `WHALE_HOME` — override the user state directory
- `WHALE_SANDBOX` — startup sandbox profile
- `WHALE_MAX_CONCURRENT_SUBAGENTS`, `WHALE_MAX_TOTAL_SUBAGENTS` —
  orchestration caps, set by the effort envelope (read-only)

Credentials are stored in the operating-system vault only: macOS Keychain,
Windows Credential Manager, or the Linux secret service (service name
`dev.whalecode.cli`).

Whale supports user, project, local-project, system, and managed policy layers.
Managed settings can narrow permissions and marketplace sources, but they
cannot add a non-DeepSeek model or redirect the direct inference route.

## Demo

Watch a scripted, keyless walkthrough of the v1.0.1 CLI: `asciinema play docs/demo.cast`
— captured headlessly from the release binary with the repo's own PTY harness (real
program output, scripted command pacing; full transcripts in [docs/demo.md](docs/demo.md)).
Replay it live with `bash scripts/demo.sh`: no API key needed; the script resolves `$WHALE`
or a local release build and runs in an isolated temp `WHALE_HOME`.

## Fork origin

Whale Code began from the public Grok Build harness
([`xai-org/grok-build`](https://github.com/xai-org/grok-build), pinned at
commit `be713136d2a69080743a3f6b3c72077057e5948f`; the upstream monorepo
source revision is recorded in [`SOURCE_REV`](SOURCE_REV)) to start from a
mature terminal, sandbox, and tool runtime. Its xAI inference, authentication, billing, sharing, telemetry, and
update paths are all disabled in this distribution, and a fail-closed DeepSeek
model policy replaced the provider assumptions at the composition boundary.
Inherited `xai-grok-*` crate names are kept deliberately so upstream security
merges stay reviewable. Whale Code is Apache-2.0, with attribution and
provenance in [`UPSTREAM.md`](UPSTREAM.md),
[`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES), and [`SOURCE_REV`](SOURCE_REV).

The long-term rule is simple: compatibility may exist at the extension and
instruction layers; inference semantics remain DeepSeek-native.

## Verification

The release gate is intentionally broader than a successful compile:

```sh
scripts/verify.sh release
scripts/package-release.sh target/release/whale "$(rustc -vV | sed -n 's/^host: //p')"
```

Release evidence, checksums, and known platform limits belong in
[`docs/release/RELEASE-CHECKLIST.md`](docs/release/RELEASE-CHECKLIST.md).
Tagged releases are rebuilt on native macOS arm64/x86_64, Linux arm64/x86_64,
and Windows x86_64 runners. The release workflow produces SHA-256 manifests
and GitHub/Sigstore build-provenance attestations before publishing.

## Docs

- [Installation](docs/INSTALL.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Security model](docs/SECURITY-MODEL.md)
- [Contributing](CONTRIBUTING.md)
- [Security policy](SECURITY.md)
- [Changelog](CHANGELOG.md)

## Contributing

Contributions are welcome. Start with [`CONTRIBUTING.md`](CONTRIBUTING.md),
keep changes narrowly reviewable, and include tests for behavior changes.
Security issues must follow [`SECURITY.md`](SECURITY.md).

## License

Whale's first-party changes and inherited first-party source are available
under the Apache License 2.0. Vendored and ported components retain their
original licenses; see [`LICENSE`](LICENSE), [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES),
and [`third_party/NOTICE`](third_party/NOTICE).
