# Observability and Privacy

Whale does not send product analytics, session traces, crash reports, feedback,
or usage data to xAI or a Whale-hosted service. The composition root forces
those inherited systems off.

## Local diagnostics

Use `whale doctor` for terminal/runtime health and `/doctor` for checks that
need a live session.

Opt into a local debug log:

```sh
WHALE_LOG_FILE=/tmp/whale.log RUST_LOG=debug whale
```

The path is literal. Logs can contain repository paths, command text, tool
errors, MCP identities, and model metadata. They should not contain the
DeepSeek key, but still require the same protection as developer logs.

## Session usage

`/context` shows context composition and pressure. `/session-info` and
`whale version --json` expose local runtime metadata. Session files under
`~/.whale/sessions/` are local JSON/JSONL state and are not uploaded by
Whale.

DeepSeek account-side usage and billing remain visible through DeepSeek's own
account tooling; Whale does not proxy or reinterpret those totals.

## Enterprise observability

Organizations can collect process stdout/stderr, JSON/JSONL headless output,
CI timings, and logs through their existing local agents. An external
OpenTelemetry bridge inherited from upstream is not part of Whale's supported
release surface until it has an explicit data-classification and redaction
review.

MCP servers, plugins, hooks, Git hosts, web fetches, and DeepSeek are separate
network actors. Their own telemetry and retention policies are outside Whale's
privacy boundary. Approve and configure them accordingly.
