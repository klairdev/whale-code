# Releasing Whale Code

Only a clean, reviewed commit may be tagged. A tag is a release request, not
proof that a release passed.

## 1. Prepare

1. Update the binary version and `CHANGELOG.md`.
2. Confirm `UPSTREAM.md`, licenses, notices, and the threat model are current.
3. Run `scripts/verify.sh release` in a clean checkout.
4. Package the local native binary and inspect its contents.
5. Record the local evidence without marking untested platforms as passed.

## 2. Tag

Create an annotated `vMAJOR.MINOR.PATCH` tag (signed when a signing key is
configured) pointing at the reviewed commit. The tag must exactly match the
binary package version.

## 3. Native build matrix

The release workflow rebuilds and smokes Whale on native GitHub-hosted runners
for:

- macOS arm64 and x86_64;
- Linux arm64 and x86_64; and
- Windows x86_64.

Each runner produces an archive, per-archive checksum, built-in command smoke
results, model-catalog boundary check, and native shell completions. macOS
binaries receive an ad hoc signature unless a future release policy adds a
Developer ID identity and notarization.

## 4. Publish

The publish job downloads every native package, independently regenerates and
checks `SHA256SUMS`, creates GitHub/Sigstore provenance attestations, and then
creates or idempotently updates the GitHub release.

Verify one artifact independently:

```sh
sha256sum --check SHA256SUMS
gh attestation verify whale-<version>-<target>.tar.gz --repo <owner>/<repo>
```

## 5. Post-release

Run a real DeepSeek coding task from a downloaded package in a disposable
repository. Confirm login/vault behavior, TUI restoration, permission prompts,
edits, tests, session resume, and logout. Record platform signing status and
any accepted limitation in the release evidence.

If an invariant fails, remove the affected assets, mark the release withdrawn,
publish the exact affected hashes, and issue a patched version. Never move an
existing release tag.
