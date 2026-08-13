# Getting Started

Whale Code is a DeepSeek-native coding agent with an interactive terminal UI
and a headless automation mode.

## Build from source

Install the Rust toolchain pinned by the repository and DotSlash:

```sh
cargo install dotslash
cargo build -p xai-grok-pager-bin --release
install -m 0755 target/release/whale ~/.local/bin/whale
```

Confirm the install:

```sh
whale version
whale doctor
```

## Authenticate

```sh
whale login
```

Whale validates your DeepSeek API key and stores it in the operating-system
credential vault. For CI or a temporary shell:

```sh
export DEEPSEEK_API_KEY='...'
```

No browser login, xAI account, Whale account, or hosted control plane is
required.

## Initialize a repository

From a Git repository:

```sh
whale init
```

This creates a concise `WHALE.md`, native `.whale/config.toml`, and useful
review/test/security specialist definitions. Existing files are preserved
unless `--force` is explicit; preview with `--dry-run`.

## Start coding

```sh
whale
```

Type a task in natural language. Whale can inspect files, edit, run shell
commands, use Git, and verify the result. Tool calls that exceed current
permission policy pause for approval.

First-class workflows also work directly from the shell:

```sh
whale run "fix the failing parser test"
whale review
whale audit
whale swarm "migrate the API in parallel and verify parity"
```

## Models and effort

Whale exposes only `deepseek-v4-pro` and `deepseek-v4-flash`.

```sh
whale models
whale --model deepseek-v4-flash
whale --thinking-effort max
whale --effort high
```

`--thinking-effort` controls native DeepSeek reasoning for each response.
`--effort` controls the broader agent topology and verification depth.

## Learn the UI

- Type `/` to discover session commands.
- Use `/help` for keyboard guidance.
- Use `/model`, `/thinking`, and `/effort` to change compute.
- Use `/plan` before a risky change.
- Use `/context` and `/compact` for long sessions.
- Use `/tasks` to inspect background work.
- Use `/permissions` and `/doctor` when behavior is blocked.
- Use `/minimal` for native terminal scrollback and `/fullscreen` to return.

Project state lives in `.whale/`; user state lives in `~/.whale/` or
`WHALE_HOME`.

Next: [Authentication](02-authentication.md),
[Configuration](05-configuration.md), and
[Permissions and Safety](22-permissions-and-safety.md).
