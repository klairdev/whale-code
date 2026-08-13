# Slash Commands

Type `/` at the start of the composer to open Whale's command menu. Continue typing to fuzzy-filter, then press `Tab` or `Enter` to accept the highlighted command. Text after the command is passed as its arguments.

The menu merges three sources:

- Whale's TUI commands
- capability-gated runtime commands
- enabled skills whose `SKILL.md` declares `user-invocable: true`

Built-ins keep their bare names when a skill collides with one. The skill remains available under its qualified scope, such as `/local:review` or `/plugin-name:review`.

## Core workflow

| Command | Purpose |
| --- | --- |
| `/init [context]` | Inspect the repository and create or refine `WHALE.md`, `.whale/config.toml`, and useful agent definitions. |
| `/plan [description]` | Enter read-only planning mode for a task. |
| `/view-plan` | Show the current saved plan. Aliases: `/show-plan`, `/plan-view`. |
| `/run [effort] <task>` | Build and verify a task end to end. |
| `/review [effort] [--fix] [target]` | Run an independent correctness review. Alias: `/code-review`. Read-only unless `--fix` is present. |
| `/audit [effort] [--fix] [target]` | Run architecture, reliability, and security review. Alias: `/security-review`. Read-only unless `--fix` is present. |
| `/swarm [effort] <task>` | Release a bounded parallel pod for a large task. |
| `/effort [auto\|low\|medium\|high\|leviathan]` | Set the orchestration topology for Whale missions. |
| `/thinking [low\|high\|max]` | Set DeepSeek's native thinking depth. Aliases: `/reasoning`, `/thinking-effort`. |

The two effort controls are intentionally separate. `/thinking` changes the depth of a DeepSeek call. `/effort` changes how many coordinated agents Whale uses and which review/test roles participate.

## Sessions and context

| Command | Purpose |
| --- | --- |
| `/new` | Start a fresh session. Alias: `/clear`. |
| `/resume` | Open the local session picker. |
| `/home` | Return to the welcome screen. Alias: `/welcome`. |
| `/delete` | Confirm and delete the current session history. |
| `/rename <title>` | Rename the current session; `--auto` restores automatic naming. Alias: `/title`. |
| `/session-info` | Show model, route, turn, and context details. Runtime aliases: `/status`, `/info`. |
| `/context` | Visualize context-window use. |
| `/compact [instructions]` | Compress conversation history while preserving the requested focus. |
| `/recap` | Summarize the session so far. Alias: `/summarize`. |
| `/rewind` | Rewind conversation state to an earlier turn. Files are not rolled back. Alias: `/undo`. |
| `/fork [--worktree\|--no-worktree] [directive]` | Branch the session into a peer agent. |
| `/dashboard` | Open the fullscreen live-agent dashboard. Aliases: `/sessions`, `/agents-dashboard`. |
| `/tasks` | List background tasks, subagents, and scheduled work. |
| `/queue` | Show prompts queued behind the active turn. |
| `/btw <question>` | Ask a side question without adding it to the primary task flow. |

## Models and permissions

| Command | Purpose |
| --- | --- |
| `/model [model]` | Pick an available DeepSeek model. Alias: `/m`. |
| `/always-approve` | Toggle permission bypass for the current session. |
| `/auto` | Toggle the safe-action permission classifier when available. |
| `/settings` | Open the settings surface. Aliases: `/config`, `/preferences`, `/prefs`. |

Whale's model picker is fail-closed: only DeepSeek catalog entries survive final route resolution. See [DeepSeek Models and Routes](11-custom-models.md).

## Repository and navigation

| Command | Purpose |
| --- | --- |
| `/cd [path]` | Change the working directory used by new agents. |
| `/find` | Search conversation scrollback in fullscreen mode. |
| `/jump` | Jump to a conversation turn. |
| `/history` | Search prompt history. |
| `/timeline` | Toggle the fullscreen timeline sidebar. |
| `/copy [N] [file]` | Copy the latest or Nth-latest response; optionally write it to a file. |
| `/export [file]` | Export the conversation. |
| `/transcript` | Open the full transcript in `$PAGER`. Alias: `/log`. |

## Extensions and memory

| Command | Purpose |
| --- | --- |
| `/hooks` | Inspect and manage hook configuration. |
| `/plugins` | Inspect and manage installed plugins. |
| `/marketplace` | Browse configured plugin marketplaces. |
| `/skills` | Inspect enabled skills and their scopes. |
| `/mcps` | Show MCP server status and management controls. |
| `/import-claude` | Import compatible Claude settings, MCP servers, hooks, paths, and permissions. |
| `/config-agents` | Manage agent definitions. Alias: `/agents`. |
| `/personas` | Create, edit, and remove reusable personas. |
| `/remember <text>` | Save an immediate memory note. |
| `/memory [on\|off]` | Browse or toggle a configured memory backend. Alias: `/mem`. |
| `/flush` | Flush session knowledge to the configured memory backend. |
| `/dream` | Consolidate saved memory topics. |

Memory commands only appear when their required backend and tools are available. Extension commands also fail closed when their registries are unavailable or untrusted.

## Background work

| Command | Purpose |
| --- | --- |
| `/loop [interval] <prompt>` | Schedule a recurring prompt. The minimum interval is 60 seconds. |
| `/goal <objective> [--budget <tokens>]` | Keep working across rounds until an independently checked condition is met. Also accepts `status`, `pause`, `resume`, and `clear`. |
| `/workflow <name> [input]` | Launch a saved workflow; also supports `pause`, `resume`, `stop`, and `save`. |
| `/workflows` | Open the live workflow-run dashboard. |
| `/deep-research <query>` | Launch a bounded parallel research workflow with evidence verification. |

These commands are capability-gated and appear only when the corresponding scheduler, goal, or workflow runtime is enabled.

## Interface

| Command | Purpose |
| --- | --- |
| `/help` | Browse commands and keyboard shortcuts. |
| `/docs [title]` | Browse Whale's bundled guides or open one by title. Aliases: `/howto`, `/guides`. |
| `/theme` | Pick a fullscreen theme, including Whale's Abyss and Pearl themes. Alias: `/t`. |
| `/minimal` | Reopen the session in scrollback-native mode. |
| `/fullscreen` | Reopen the session in fullscreen mode. Alias: `/full`. |
| `/compact-mode` | Toggle a denser layout. |
| `/multiline` | Swap Enter and Shift+Enter behavior. Alias: `/ml`. |
| `/vim-mode` | Toggle vim-style scrollback keys. |
| `/timestamps` | Toggle message timestamps. |
| `/toggle-mouse-reporting` | Toggle terminal mouse reporting. |
| `/edit-prompt` | Open an external editor for an empty prompt in minimal mode. |
| `/expand` | Reprint the last collapsed block in minimal mode. |
| `/doctor [fix]` | Diagnose the current installation and session, then offer safe fixes where supported. |
| `/quit` | Exit Whale. Alias: `/exit`. |

Fullscreen-only commands are hidden in minimal mode; minimal-only commands are hidden in fullscreen mode. `/minimal` and `/fullscreen` preserve the current conversation.

## Skills and MCP prompts

An enabled user-invocable skill is callable exactly like a built-in:

```text
/commit prepare a focused commit
/local:release run the project release checklist
```

MCP servers may advertise prompts dynamically. Whale exposes those through the same command discovery pipeline with a qualified server namespace so they cannot silently replace a built-in.

## While Whale is working

Commands submitted while a model turn is active are queued unless the command is implemented as an immediate local UI action. `/tasks`, `/queue`, `/context`, and `/session-info` are safe ways to inspect current state without changing the active task.

Whale does not expose provider billing, social sharing, image generation, browser login, or xAI data-retention commands. Authentication is handled by `whale login` and `whale logout` at the shell, and the only supported inference models are DeepSeek models.
