# Security Policy

Whale is an autonomous development tool with access to source code, processes,
credentials exposed to its environment, and explicitly approved external
services. Security reports are treated as product-security reports, not ordinary
bug reports.

## Reporting a vulnerability

Use the repository host's private security-advisory flow. Include:

- affected commit or release;
- operating system and execution mode;
- the required permission, sandbox, plugin, MCP, or configuration state;
- reproduction steps or a minimal proof of concept;
- impact and any evidence of cross-boundary access; and
- whether the issue is already public or actively exploited.

Do not open a public issue, publish an exploit, or include real API keys,
private source, session transcripts, or customer data. If the repository host
does not expose private advisories, contact the maintainers through the private
address listed on that host before disclosure.

Maintainers should acknowledge a complete report within three business days,
provide a triage decision within seven, and coordinate disclosure after a fix
is available. These are targets, not a warranty.

## High-priority classes

- permission bypass or sandbox escape;
- command execution without the required approval;
- writes outside approved workspace roots;
- secret exposure in logs, sessions, telemetry, crash reports, or prompts;
- inference routing to a non-DeepSeek model or unapproved endpoint;
- plugin, hook, skill, MCP, or marketplace trust bypass;
- path traversal, symlink escape, or worktree isolation failure;
- cross-session or cross-user data disclosure;
- signature, checksum, update, or package supply-chain bypass; and
- denial of service that leaves persistent child processes or locks.

## Security invariants

- Direct inference is pinned to `https://api.deepseek.com`.
- The runtime model catalog is allowlisted to DeepSeek V4 Pro and V4 Flash.
- API keys come from `DEEPSEEK_API_KEY` or the OS credential vault.
- Read-only review/audit modes cannot mutate the workspace by prompt choice.
- Managed policy may narrow permissions but cannot widen a user or system deny.
- Remote plugins require explicit trust; marketplace sources can be allowlisted
  and commit-SHA pinning is required by default. A private development setup
  may explicitly opt out, but release policy must not.
- Hooks and MCP tools pass through their dedicated trust and permission layers.
- Agent concurrency and total child runs are independently bounded at launch;
  live mission policy may narrow but cannot raise those ceilings.

The detailed threat model is in [`docs/SECURITY-MODEL.md`](docs/SECURITY-MODEL.md).

## Supported code

Security fixes target the current `whale/main` branch and the latest signed
release. Older source snapshots may receive a patch when the issue is severe
and the backport is low risk.

## Safe research

Use repositories and credentials you own or are authorized to test. Do not
target third-party MCP servers, plugin sources, DeepSeek accounts, or shared
systems. Good-faith local research that respects these limits is welcome.
