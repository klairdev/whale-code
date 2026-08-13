# Contributing to Whale Code

Whale welcomes focused, reviewable contributions that preserve its
DeepSeek-native product contract.

## Before changing code

1. Search existing issues and pull requests.
2. For a large architectural change, open a design discussion first.
3. Keep provider work inside the Whale policy/composition boundary.
4. Do not broadly rename inherited `xai-grok-*` crates. Those names are an
   intentional merge seam for upstream security and reliability fixes.

## Non-negotiable boundaries

- Do not add another model family.
- Do not make a non-conformant gateway silently available.
- Do not weaken permission, sandbox, credential, marketplace, or plugin trust
  checks for convenience.
- Do not add required telemetry, cloud accounts, or hosted control planes.
- Never commit keys, session data, private repositories, or generated secrets.

Compatibility for instructions, skills, plugins, MCP, and agent protocols is
welcome when inference remains DeepSeek-only.

## Development

Use the pinned Rust toolchain and pinned DotSlash release:

```sh
cargo install dotslash --locked --version 0.5.7
scripts/verify.sh fast
```

Run the smallest relevant tests while iterating, then the full gate before
requesting review:

```sh
scripts/verify.sh full
```

Behavior changes need tests. Security-sensitive changes should include a
negative test proving the old bypass or unsafe state remains rejected.

## Pull requests

- Explain the user-visible outcome and why the chosen layer owns it.
- List tests and manual checks actually run.
- Call out permission, network, persistence, and compatibility effects.
- Keep generated or formatting-only changes separate when practical.
- Update user documentation and third-party notices when applicable.

By contributing, you agree that your contribution is licensed under Apache
License 2.0 and that you have the right to submit it.
