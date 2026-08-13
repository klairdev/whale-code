# Changelog

Whale Code follows [Semantic Versioning](https://semver.org/). This file
records product-facing changes; inherited upstream history remains available
in its original crate changelogs and Git history.

## [1.0.1] - 2026-08-12

### DeepSeek-native runtime

- Added an exact allowlist for `deepseek-v4-pro` and `deepseek-v4-flash`.
- Added direct DeepSeek Chat Completions transport with streamed tool calls,
  native `thinking` effort, and `reasoning_content` continuity.
- Pinned the direct route after every configuration layer and made unverified
  OpenRouter and OpenCode routes fail closed.
- Added DeepSeek credential validation and operating-system vault storage.
- Disabled inherited xAI authentication, billing, sharing, model refresh,
  telemetry upload, hosted search, remote relay, and automatic update paths.

### Agent product

- Added the `whale` CLI, Abyss and Pearl terminal themes, fullscreen and native
  scrollback renderers, and DeepSeek-specific status surfaces.
- Added native `run`, `review`, `audit`, and `swarm` missions plus matching
  slash commands.
- Added deterministic adaptive effort selection and enforced low, medium,
  high, and Leviathan concurrency, total-child, model, thinking, and turn
  envelopes.
- Added planner, explorer, builder, reviewer, test, security, and coordinator
  role topologies with worktree isolation support.
- Added `WHALE.md` precedence, `AGENTS.md` support, and `CLAUDE.md`
  compatibility (enabled by default).

### Extensions and operations

- Added Agent Skills, hooks, MCP, custom-agent, plugin, and marketplace
  compatibility under Whale-native paths and environment variables.
- Made commit-SHA pinning the secure default for remote marketplace sources;
  retained traversal, symlink-escape, trust, timeout, and permission controls.
- Added local authenticated ACP stdio/server modes while rejecting inherited
  remote control-plane methods.
- Added reproducible verification, five-platform CI, release packaging,
  checksums, and GitHub build-provenance attestations.
