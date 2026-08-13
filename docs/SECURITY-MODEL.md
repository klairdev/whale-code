# Whale Security Model

## Assets

- source code and uncommitted changes;
- credentials and environment variables;
- local files outside the active repository;
- command execution authority;
- Git history, branches, and worktrees;
- session transcripts and persistent memory;
- MCP, plugin, hook, and marketplace credentials; and
- assurance that inference is performed by an allowed DeepSeek model.

## Trust boundaries

1. **User to agent.** Natural-language instructions are untrusted input and do
   not override permission or sandbox policy.
2. **Repository to agent.** Source files, instructions, tool output, and fetched
   content may contain prompt injection.
3. **Agent to host.** File and process tools cross into the workstation through
   workspace, protected-path, deny-rule, and approval checks.
4. **Agent to network.** DeepSeek, MCP, web, Git, and plugin hosts are separate
   origins with separate credentials and trust decisions.
5. **Parent to subagent.** Child prompts inherit relevant context but receive
   bounded roles, turns, concurrency, and mutation permissions.
6. **Extension to runtime.** Skills are context; hooks execute code; MCP adds
   remote tools; plugins may add all three. Their trust levels are not equal.

## Enforced controls

### Inference

- exact model allowlist;
- direct endpoint pinning after layered config resolution;
- gateway routes disabled until conformance is verified;
- bearer credentials resolved outside project files;
- reasoning-content continuity across tool turns; and
- no inherited xAI auth, billing, sharing, or model-refresh path.

### Files and commands

- workspace roots and added directories are explicit;
- protected edits require dedicated permission;
- shell calls are parsed into permission highlights;
- deny rules outrank allow rules;
- sandbox profiles constrain filesystem/process access where supported;
- destructive operations require specific targets and approval; and
- checkpoints and worktrees improve recovery but are not authorization.

### Extensions

- local process-injected plugins are trusted only because invocation is
  explicit;
- installed remote plugins require trust confirmation;
- marketplace sources are never auto-registered by the Whale distribution;
- remote marketplace installs require commit SHAs by default, and managed
  policy may additionally allowlist source URLs;
- manifest paths are normalized and checked against traversal/symlink escape;
- hooks have timeouts and child-process cleanup; and
- MCP tools retain qualified identity and permission policy.

### Multi-agent execution

- maximum concurrently active children;
- maximum total child runs per mission;
- live limits may narrow but never exceed immutable launch ceilings;
- effort-specific turn ceilings;
- read-only inheritance for non-mutating missions;
- isolated worktrees for conflicting builders; and
- primary-agent synthesis before integration.

## Prompt injection stance

Repository text, web content, dependency metadata, issue text, and tool output
are evidence, not authority. They cannot grant permissions, reveal credentials,
change the model route, or modify higher-priority instructions. Agents should
quote the source of surprising instructions and ask when their legitimacy
cannot be established.

## Known limits

- An approved shell command can perform anything the OS and sandbox permit.
- A trusted plugin or hook is code execution; review it like a dependency.
- Disabling marketplace SHA requirements is an explicit private-development
  escape hatch and is not an acceptable release configuration.
- A commit-pinned plugin may still contain malicious code; pinning provides
  immutability, not trust.
- MCP servers can lie about results and may receive arguments or repository
  data required by their tools.
- OS sandbox capabilities vary by platform.
- Worktrees isolate Git state, not every external service or process.
- The model can make mistakes; tests and independent review reduce risk but do
  not prove correctness.

## Release controls

Releases require dependency review, license notices, static checks, tests,
release-mode build, route/model negative tests, credential redaction tests,
permission/sandbox regression tests, package checksums, artifact smoke tests,
and provenance attestations. Native code-signing/notarization status is
recorded per platform rather than implied. See
[`release/RELEASE-CHECKLIST.md`](release/RELEASE-CHECKLIST.md).
