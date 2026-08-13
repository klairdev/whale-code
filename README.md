# Whale Code

```text
⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⠀⢀⣠⣤⣤⣄
⠀⣠⡾⠛⣦⠀⠀⠀⠀⢀⣴⣿⣿⣿⣿⣿⣿⣆
⢰⡟⠀⠀⠘⢷⣤⣤⣴⣿⣿⣿⣿⣿⣿⡿⠛⠁
⠀⠻⣦⣀⣴⠟⠉⠙⢿⣿⣿⣿⣿⠟⠁
⠀⠀⠈⠉⠁⠀⠀⠀⠀⠙⠻⠿⠋
```

**DeepSeek with hands. Release the pod.**

Whale Code is an open-source, DeepSeek-native coding agent for the terminal.
It explores repositories, edits files, runs commands, manages Git worktrees,
uses MCP servers and plugins, delegates to specialist agents, and verifies its
own work through an interactive TUI or a headless CLI.

Whale is not a generic model wrapper. Its model catalog, request shape,
reasoning controls, context policy, orchestration, and recovery behavior are
designed around DeepSeek.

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

## Quick start

### Build

Requirements:

- the Rust toolchain pinned by [`rust-toolchain.toml`](rust-toolchain.toml)
- [DotSlash](https://dotslash-cli.com) for hermetic build tools in `bin/`
- `protoc` when DotSlash cannot resolve the pinned copy

```sh
cargo install dotslash
cargo build -p xai-grok-pager-bin --release
install -m 0755 target/release/whale ~/.local/bin/whale
```

The package retains inherited internal crate names so upstream security fixes
remain reviewable; the built product and executable are named `whale`.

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

### Use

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

Whale reads project guidance in this order:

1. `WHALE.md`
2. `AGENTS.md`
3. optional `CLAUDE.md` compatibility

Native project extensions live in `.whale/skills/`, `.whale/agents/`,
`.whale/rules/`, and `.whale/config.toml`. Existing Agent Skills, MCP
configuration, and common Claude-compatible plugin layouts can be imported
without making Claude a supported inference provider.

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
whale sessions            Find and resume durable sessions
whale mcp                 Manage MCP servers
whale plugin              Manage plugins and explicit marketplace sources
whale worktree            Manage isolated Git worktrees
whale completions <shell> Generate shell completion scripts
```

Inside a session, type `/` to discover context-aware commands. Important
workflows include `/plan`, `/model`, `/thinking`, `/effort`,
`/compact`, `/context`, `/permissions`, `/tasks`, `/skills`,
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

[permissions]
default = "ask"

[marketplace]
require_sha = true
```

Whale supports user, project, local-project, system, and managed policy layers.
Managed settings can narrow permissions and marketplace sources, but they
cannot add a non-DeepSeek model or redirect the direct inference route.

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

## Architecture and provenance

Whale currently derives from the public Grok Build harness so it can begin with
a mature tool/runtime substrate while replacing provider assumptions at the
composition boundary. See:

- [architecture](docs/ARCHITECTURE.md)
- [security model](docs/SECURITY-MODEL.md)
- [upstream provenance](UPSTREAM.md)
- [third-party notices](THIRD-PARTY-NOTICES)

The long-term rule is simple: compatibility may exist at the extension and
instruction layers; inference semantics remain DeepSeek-native.

## Contributing

Contributions are welcome. Start with [`CONTRIBUTING.md`](CONTRIBUTING.md),
keep changes narrowly reviewable, and include tests for behavior changes.
Security issues must follow [`SECURITY.md`](SECURITY.md).

## License

Whale's first-party changes and inherited first-party source are available
under the Apache License 2.0. Vendored and ported components retain their
original licenses; see [`LICENSE`](LICENSE), [`THIRD-PARTY-NOTICES`](THIRD-PARTY-NOTICES),
and [`third_party/NOTICE`](third_party/NOTICE).
