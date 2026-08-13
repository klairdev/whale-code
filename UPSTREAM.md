# Upstream Provenance

Whale Code began from the public Grok Build harness:

- repository: `https://github.com/xai-org/grok-build.git`
- pinned public commit: `be713136d2a69080743a3f6b3c72077057e5948f`
- local provenance tag: `upstream-grok-build-be713136`
- upstream monorepo source revision: recorded in [`SOURCE_REV`](SOURCE_REV)

The fork preserves inherited internal crate names to keep future upstream
security, terminal, sandbox, and tool-runtime changes auditable. Public product
names, paths, environment variables, models, endpoints, credentials, commands,
themes, instructions, and documentation are owned by Whale.

## Deliberate divergence

Whale replaces or disables:

- xAI inference, authentication, billing, sharing, telemetry upload, consumer
  promotions, remote model catalogs, and auto-update services;
- arbitrary model-provider configuration;
- inherited vendor marketplace auto-registration;
- Grok project state and instruction precedence; and
- unbounded or provider-agnostic orchestration policy.

Whale adds:

- a fail-closed DeepSeek model and route policy;
- DeepSeek thinking and tool-call continuity;
- secure DeepSeek credential handling;
- native `WHALE.md`, `.whale/`, `~/.whale/`, and `WHALE_*` surfaces;
- adaptive bounded pod orchestration and specialist agents; and
- the Abyss/Pearl terminal design system.

## Merge policy

Upstream changes are imported into a temporary branch, reviewed by subsystem,
and tested against Whale's provider and branding invariants before landing.
Provider/auth/model/telemetry/update changes never merge mechanically.

The upstream project's names and trademarks belong to their respective owners.
Whale Code is an independent open-source project.
