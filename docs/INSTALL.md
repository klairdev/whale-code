# Installing Whale Code

Whale is distributed as a single executable plus documentation and shell
completions. It does not require a hosted Whale account.

## From a release archive

1. Download the archive for your native platform and its checksum.
2. Verify the checksum before extracting.
3. Move `bin/whale` (`bin/whale.exe` on Windows) to a directory on `PATH`.
4. Run `whale doctor`, then `whale login`.

On macOS or Linux:

```sh
shasum -a 256 -c whale-*.sha256  # use sha256sum -c on Linux
tar -xzf whale-*.tar.gz
install -m 0755 whale-*/bin/whale ~/.local/bin/whale
whale doctor
whale login
```

On Windows, verify with `Get-FileHash -Algorithm SHA256`, extract the ZIP, and
place `whale.exe` in a directory listed by `PATH`.

For a GitHub-hosted release, verify build provenance as well:

```sh
gh attestation verify whale-<version>-<target>.tar.gz --repo <owner>/<repo>
```

The macOS archives currently carry a verifiable ad hoc signature. That proves
the binary was not modified after packaging but is not Apple Developer ID
notarization. Windows Authenticode and Apple notarization status are always
stated in the release evidence; never infer them from the archive alone.

## From source

Install Rust 1.94.0 and DotSlash 0.5.7, then:

```sh
cargo build -p xai-grok-pager-bin --release --locked
install -m 0755 target/release/whale ~/.local/bin/whale
```

Whale verifies a DeepSeek key before storing it in the operating-system vault.
In CI, set `DEEPSEEK_API_KEY` in the job's secret store instead.
