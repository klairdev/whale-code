# Release Checklist

Record command output, platform, commit, Rust version, and artifact hashes in
the release evidence. A checkbox without evidence is not a release gate.

## Source and policy

- [ ] Release commit is identified and the worktree is clean.
- [ ] Upstream provenance tag and `UPSTREAM.md` are current.
- [ ] `LICENSE`, `THIRD-PARTY-NOTICES`, and vendored notices are complete.
- [ ] No credentials, private paths, session data, or generated secrets exist.
- [ ] Public docs and `whale --help` match current behavior.
- [ ] Model catalog contains only approved DeepSeek IDs.
- [ ] Direct route remains pinned; gateway routes remain fail closed unless
      conformance evidence is attached.

## Automated gate

```sh
scripts/verify.sh release
```

Manual release gates (not automated by `verify.sh`):

- [ ] Dependency audit has no unaccepted critical/high advisory.
- [ ] Secret scan is clean.
- [ ] Security diff review is complete.

## Behavioral smoke tests

- [ ] `whale --help`, `version --json`, `models`, and shell completions.
- [ ] `whale init` in an empty Git repository.
- [ ] Direct fake-key request reaches only `api.deepseek.com`.
- [ ] Non-DeepSeek model and endpoint overrides fail closed.
- [ ] Low/high/max thinking request shapes are captured and validated.
- [ ] Tool call, tool result, and `reasoning_content` round-trip.
- [ ] Interactive fullscreen and scrollback modes launch and restore terminal.
- [ ] Permission allow/ask/deny and read-only review behavior.
- [ ] Plugin trust, SHA policy, path traversal, and source allowlist.
- [ ] MCP discovery, qualified permissions, cancellation, and timeout.
- [ ] Session save/resume/rewind and context compaction.
- [ ] Subagent parallel and total caps; cancellation cleans child processes.
- [ ] Git worktree isolation and integration failure recovery.

## Platform matrix

| Platform | Build | TUI | OS vault | Sandbox | Package smoke |
|---|---|---|---|---|---|
| macOS arm64 | [ ] | [ ] | [ ] | [ ] | [ ] |
| macOS x86_64 | [ ] | [ ] | [ ] | [ ] | [ ] |
| Linux x86_64 | [ ] | [ ] | [ ] | [ ] | [ ] |
| Linux arm64 | [ ] | [ ] | [ ] | [ ] | [ ] |
| Windows x86_64 | [ ] | [ ] | [ ] | [ ] | [ ] |

Unsupported or untested cells must be called out in release notes.

## Artifact

- [ ] Binary name is `whale`; executable permissions are correct.
- [ ] Artifact contains README, license, notices, changelog, and completions.
- [ ] Archive extracts without absolute paths or traversal entries.
- [ ] SHA-256 checksums are generated and independently verified.
- [ ] GitHub/Sigstore build-provenance attestations verify for every archive.
- [ ] Signing/notarization status is recorded for each platform.
- [ ] Installed artifact passes `whale doctor` and a real DeepSeek coding task.

## Release decision

- commit:
- version:
- date:
- release manager:
- evidence location:
- accepted limitations:
- rollback/revocation procedure:

The detailed operator procedure is in [`RELEASING.md`](RELEASING.md).
