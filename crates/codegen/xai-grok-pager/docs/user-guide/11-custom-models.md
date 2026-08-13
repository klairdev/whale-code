# DeepSeek Models and Routes

Whale is intentionally not a generic multi-provider client. Its inference
catalog contains only DeepSeek models whose request and tool semantics are
validated by the runtime.

## Supported models

| Model | Intended use | Context | Maximum output |
|---|---|---:|---:|
| `deepseek-v4-pro` | highest-quality coding and synthesis | 1,000,000 | 384,000 |
| `deepseek-v4-flash` | fast, economical focused work | 1,000,000 | 384,000 |

List the runtime catalog:

```sh
whale models
```

Select a model at launch:

```sh
whale --model deepseek-v4-pro
whale --model deepseek-v4-flash
```

Or switch in the TUI:

```text
/model deepseek-v4-pro
```

Any unrecognized model, including another DeepSeek alias, is rejected. Whale
does not silently translate `deepseek-chat`, `deepseek-reasoner`, or a
gateway's `auto` model into a supported model.

## Native thinking

DeepSeek thinking is enabled by default. Select native thinking intensity with:

```sh
whale --thinking-effort low
whale --thinking-effort high
whale --thinking-effort max
```

Inside a session:

```text
/thinking low
/thinking high
/thinking max
```

This is distinct from Whale's orchestration effort:

- `--thinking-effort` controls one DeepSeek request.
- `--effort` controls model choice, role topology, concurrency, reviews, and
  total work limits for the session.

Whale preserves DeepSeek's `reasoning_content` between an assistant tool call
and the following tool-result turn. Dropping it can invalidate a thinking-mode
conversation, so this is enforced in the sampler rather than left to plugins.

## Inference routes

The shipping route is:

```text
https://api.deepseek.com/chat/completions
```

Whale pins the base URL, bearer authentication, Chat Completions protocol,
model allowlist, context size, and DeepSeek reasoning metadata after all config
layers are loaded. A project config or managed policy cannot redirect direct
inference to another provider.

Route identities for OpenCode and OpenRouter exist in the policy crate so they
can be evaluated without redesigning configuration later. They are currently
marked non-conformant and fail closed.

A gateway is eligible only after automated conformance proves that it:

1. serves the exact allowed DeepSeek model;
2. preserves provider/model provenance;
3. forwards native `thinking` and `reasoning_effort`;
4. round-trips `reasoning_content` during tool use;
5. preserves streaming tool-call IDs and arguments;
6. does not substitute, quantize, or route to another model without explicit
   attestation; and
7. passes Whale's retry, cancellation, timeout, and malformed-stream tests.

Cost aggregation alone is not enough to qualify a route.

## Credentials

For interactive use:

```sh
whale login
```

For CI:

```sh
export DEEPSEEK_API_KEY='...'
```

The environment takes precedence over the operating-system credential vault.
Whale never accepts API keys in model configuration, query parameters, project
instructions, or command history.

## Configuration

You may choose the default supported model and native effort:

```toml
[models]
default = "deepseek-v4-pro"
default_reasoning_effort = "high"
```

Legacy custom-provider fields may still deserialize inside inherited crates for
session and upstream compatibility, but the final Whale catalog resolver drops
non-DeepSeek entries and re-pins every surviving model to the verified direct
route. They are not a supported extension point.

To add capabilities around DeepSeek, use tools, MCP servers, skills, hooks,
plugins, or custom agents instead of replacing the inference model.
