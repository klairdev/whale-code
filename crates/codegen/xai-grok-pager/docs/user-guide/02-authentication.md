# Authentication

Whale authenticates directly to the DeepSeek API. It does not support xAI
OAuth, browser login, OIDC, subscription sessions, or external model-provider
tokens.

## Interactive login

```sh
whale login
```

The command:

1. reads the key without echoing it;
2. rejects empty/control-character values;
3. calls DeepSeek's model endpoint to verify the credential;
4. stores the key in the OS credential vault; and
5. never writes it to `config.toml`, session history, or logs.

Supported vaults are macOS Keychain, Windows Credential Manager, and the Linux
secret service available through the system keyring.

Remove the stored key:

```sh
whale logout
```

## Environment authentication

Set `DEEPSEEK_API_KEY` for CI, containers, ephemeral shells, or secret
managers:

```sh
export DEEPSEEK_API_KEY='...'
whale run "run the tests and report failures"
```

The environment value takes precedence over the OS vault. An invalid
environment value is ignored rather than persisted.

Prefer your CI platform's masked secret facility. Do not put a key in:

- `WHALE.md`, `AGENTS.md`, or prompts;
- `.whale/config.toml`;
- command-line arguments;
- plugin manifests or marketplace indexes;
- MCP arguments;
- query parameters; or
- committed `.env` files.

## Network route

Shipping inference is pinned to:

```text
https://api.deepseek.com
```

Model configuration cannot redirect this direct route. Reserved OpenCode and
OpenRouter routes remain disabled until their DeepSeek conformance is verified.

Corporate TLS inspection can use the repository's extra-CA support, but a CA
changes transport trust and should be deployed through your normal device
management process. It does not change the allowed host or model.

## Troubleshooting

```sh
whale models
whale login
```

- **401/403:** verify the key and DeepSeek account permissions.
- **Timeout/DNS/TLS:** verify access to `api.deepseek.com`, proxy policy, and
  any enterprise CA.
- **Credential vault unavailable:** use `DEEPSEEK_API_KEY` for that process.
- **Wrong model error:** use one of the exact IDs shown by `whale models`.

Whale redacts credential values from `Debug` output. Treat full process
environment dumps and third-party hooks as sensitive regardless.
