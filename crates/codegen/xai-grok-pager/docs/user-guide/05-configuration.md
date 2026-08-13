# Configuration

Whale works without a config file. Add only settings you intend to own.

## Locations and precedence

Configuration is resolved from restrictive policy to local preference:

1. system requirements under `/etc/whale/` where supported;
2. managed policy;
3. CLI flags and supported `WHALE_*` environment variables;
4. project `.whale/config.toml` files from repository root to the working
   directory;
5. user `~/.whale/config.toml`; and
6. built-in defaults.

Denies and hard requirements cannot be weakened by a lower layer. Set
`WHALE_HOME` to relocate user state.

## Recommended starter

```toml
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

[features]
memory = true
subagents = true
```

Run `whale inspect` to see discovered instructions and extensions. Use
`/settings` for interactive settings and `whale doctor` for terminal/runtime
diagnostics.

## Models

Only the exact built-in DeepSeek models are supported:

```toml
[models]
default = "deepseek-v4-flash"       # or deepseek-v4-pro
default_reasoning_effort = "high"   # low, high, max
```

Custom endpoints, arbitrary model IDs, xAI auth, and provider-specific headers
are not supported product surfaces. The final catalog resolver drops
non-DeepSeek entries and re-pins allowed entries to the direct DeepSeek route.

See [DeepSeek Models and Routes](11-custom-models.md).

## Interface

```toml
[ui]
theme = "auto"             # auto, abyss, pearl, tokyonight, rosepine-moon, oscura-midnight
screen_mode = "minimal"    # fullscreen or minimal
simple_mode = true
vim_mode = false
```

The `WHALE_THEME` and `LC_WHALE_THEME` variables can force a theme for a
session. `NO_COLOR` is respected.

## Permissions and sandbox

Permission rules can allow, ask, or deny file, shell, and MCP operations. A
deny wins over ask, and ask wins over allow. Use config for stable policy and
the TUI for temporary grants.

```sh
whale --permission-mode auto
whale --sandbox workspace
```

`WHALE_SANDBOX` is the environment equivalent. See
[Permissions and Safety](22-permissions-and-safety.md) and
[Sandbox Mode](18-sandbox.md).

## Extensions

Native locations:

```text
.whale/skills/
.whale/agents/
.whale/rules/
.whale/hooks/
~/.whale/plugins/
```

Claude/Cursor compatibility can be disabled per extension type under
`[compat.claude]` and `[compat.cursor]`. Compatibility imports
configuration and extension conventions; it never enables those vendors as
inference providers.

Marketplace sources are explicit:

```toml
[marketplace]
require_sha = true

[[marketplace.sources]]
name = "Internal"
git = "https://git.example.com/agent-plugins.git"
```

Whale does not auto-register a vendor marketplace.

## Hooks and notifications

Notification hooks receive `WHALE_EVENT`, `WHALE_MESSAGE`, and
`WHALE_SESSION_ID`. Lifecycle hooks receive `WHALE_HOOK_EVENT`,
`WHALE_HOOK_NAME`, `WHALE_SESSION_ID`, and `WHALE_WORKSPACE_ROOT`.
Imported hooks also receive compatibility aliases.

## Supported native environment controls

Common variables include:

| Variable | Purpose |
|---|---|
| `DEEPSEEK_API_KEY` | DeepSeek credential for this process |
| `WHALE_HOME` | User state/config root |
| `WHALE_THEME` | Theme or `auto` |
| `WHALE_LOG_FILE` | Local debug log path |
| `WHALE_MEMORY` | Enable/disable memory |
| `WHALE_SUBAGENTS` | Enable/disable child agents |
| `WHALE_WORKFLOWS` | Enable/disable workflows |
| `WHALE_SANDBOX` | Requested sandbox profile |
| `WHALE_WEB_FETCH` | Enable/disable web fetch |
| `WHALE_MARKETPLACE_REQUIRE_SHA` | Require pinned plugin revisions |
| `WHALE_MCP_STARTUP_TIMEOUT_SECS` | MCP startup deadline |
| `WHALE_MAX_MCP_OUTPUT_BYTES` | MCP output ceiling |

Whale bridges this documented allowlist into inherited low-level readers.
Undocumented `WHALE_*` flags are compatibility internals and may disappear.

## Privacy

This distribution forces inherited product telemetry, error reporting, trace
upload, sharing, consumer billing, remote model refresh, and auto-updating off.
Local logs are opt-in through `WHALE_LOG_FILE`. See
[Observability](24-monitoring-usage.md).
