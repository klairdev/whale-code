# Whale Architecture

Whale is a layered Rust workspace. The composition root enforces a narrow
DeepSeek product contract while retaining a mature inherited substrate for
terminal rendering, tools, sessions, Git, sandboxing, MCP, and extensions.

```mermaid
flowchart TD
    User["CLI / Abyss TUI / Headless / ACP"] --> Compose["Whale composition root"]
    Compose --> Policy["DeepSeek model + route policy"]
    Compose --> Orchestrator["Effort and mission orchestrator"]
    Compose --> Runtime["Agent runtime"]
    Policy --> Sampler["DeepSeek sampler"]
    Sampler --> API["api.deepseek.com"]
    Runtime --> Tools["Files / Shell / Git / Direct fetch / Tasks"]
    Runtime --> Extensions["Skills / Plugins / Hooks / MCP"]
    Runtime --> State["Sessions / Goals / Memory / Checkpoints"]
    Orchestrator --> Specialists["Planner / Builders / Review / Test / Security"]
    Specialists --> Runtime
```

## Composition boundary

`crates/codegen/xai-grok-pager-bin` builds the `whale` executable. Before
the inherited runtime starts, it:

1. normalizes first-class missions;
2. resolves bounded orchestration effort;
3. sets model, thinking, turn, and child-agent ceilings;
4. resolves credentials;
5. loads layered policy; and
6. re-pins the final model catalog to verified DeepSeek routes.

This final re-pin is important: filtering only the built-in JSON would still
allow a later config or cached catalog to reintroduce another provider.

## Native Whale crates

- `whale-deepseek`: exact model IDs, capabilities, routes, request policy,
  and conformance status.
- `whale-credentials`: environment/OS-vault credential resolution with
  redacted debug behavior.
- `whale-orchestrator`: effort selection, mission contracts, role topology,
  concurrency, total-agent, worktree, review, and turn ceilings.

## Agent loop

The runtime repeatedly:

1. assembles system policy, repository guidance, skills, memory, and the active
   task;
2. streams a DeepSeek response;
3. validates tool calls and obtains required permission;
4. executes tools through workspace/sandbox boundaries;
5. returns tool results while preserving DeepSeek reasoning continuity;
6. compacts before context exhaustion; and
7. stops only on completion, cancellation, budget/turn limits, or a blocking
   permission/error state.

## Instruction and extension precedence

Native repository instructions use `WHALE.md`, followed by `AGENTS.md`, with
optional `CLAUDE.md` import compatibility. Native extensions under
`.whale/` take precedence over compatible imported locations.

Extensions add tools or context; they cannot replace the model resolver.

## Orchestration

Low effort runs one agent. Medium adds an independent reviewer. High introduces
planning, separable builders, tests, and review. Leviathan allows the full
specialist pod. Parallel and total child counts are separate hard limits, and
the coordinator stops admitting children at either limit. A live mission may
narrow its own scheduler budget, but the runtime intersects that value with
the immutable launch ceiling; it cannot increase authority or cost after
startup.

Review and audit are read-only unless `--fix` is explicit. The runtime
permission mode enforces that boundary.

## State

- project: `WHALE.md`, `.whale/`
- user: `~/.whale/`
- system policy: `/etc/whale/` where supported
- credentials: OS vault or process environment
- Git isolation: worktrees plus checkpoints

Session persistence stores messages and tool state but must not serialize API
keys. Sensitive environment values remain outside the conversation model.

Whale has no hosted-search dependency. The inherited xAI search path is forced
off in production. Direct URL fetch remains permission-aware, and broader
search can be supplied explicitly through a trusted MCP server.

## Upstream seam

Internal `xai-grok-*` names are not the public architecture. They remain to
make upstream diffs reviewable. Renaming hundreds of crates would increase
merge risk without strengthening the product boundary; public leakage is
instead caught by CLI, TUI, documentation, and binary-surface tests.
