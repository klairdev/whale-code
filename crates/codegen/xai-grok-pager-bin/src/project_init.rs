use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use xai_grok_pager::app::ProjectInitArgs;

const WHALE_MD: &str = r#"# WHALE.md

This repository is worked on with Whale Code.

## Product intent

- Describe what this project does and the user outcome it must protect.
- Record non-obvious architectural boundaries and compatibility requirements.

## Engineering rules

- Preserve existing behavior unless the task explicitly changes it.
- Inspect before editing; keep changes scoped and reviewable.
- Never commit credentials, generated secrets, or private user data.
- Add or update tests for behavior changes.
- Run the repository's relevant format, lint, type, test, and build checks before reporting completion.

## Repository commands

- Build: replace with this repository's build command.
- Test: replace with this repository's test command.
- Lint: replace with this repository's lint command.
- Verify: replace with the strongest local release check.

## Definition of done

- The requested behavior works.
- Relevant checks pass.
- Security, failure modes, and migration impact were considered.
- Documentation reflects any public behavior or configuration change.
"#;

const CONFIG_TOML: &str = r#"# Project-scoped Whale configuration.
# User and managed policy may further restrict these settings.

[ui]
theme = "abyss"
screen_mode = "fullscreen"

[subagents]
enabled = true
max_depth = 2
max_concurrent = 5
limit_behavior = "queue"
workflow_max_concurrent = 5

[memory]
enabled = true
"#;

const REVIEWER_AGENT: &str = r#"---
name: reviewer
description: Independent correctness and maintainability reviewer
capabilityMode: read-only
model: deepseek-v4-pro
effort: max
---

Review independently. Trace behavior through callers, tests, and failure paths. Report only actionable, evidence-backed findings with precise file locations. Do not edit files.
"#;

const TEST_AGENT: &str = r#"---
name: test
description: Verification and regression specialist
capabilityMode: execute
model: deepseek-v4-pro
effort: high
---

Determine the strongest relevant verification for the change. Run focused checks first, then broader checks. Diagnose failures and distinguish product defects from environment limitations. Do not edit files.
"#;

const SECURITY_AGENT: &str = r#"---
name: security
description: Trust-boundary and exploitability reviewer
capabilityMode: read-only
model: deepseek-v4-pro
effort: max
---

Map assets, trust boundaries, attacker-controlled inputs, privileged operations, and external effects. Validate source-to-sink reachability before assigning severity. Report concrete exploit conditions and mitigations. Do not edit files.
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WriteOutcome {
    Created,
    Replaced,
    Preserved,
}

pub fn run(args: &ProjectInitArgs) -> Result<()> {
    let cwd = std::env::current_dir().context("resolve current project directory")?;
    let files = [
        (PathBuf::from("WHALE.md"), WHALE_MD),
        (PathBuf::from(".whale/config.toml"), CONFIG_TOML),
        (PathBuf::from(".whale/agents/reviewer.md"), REVIEWER_AGENT),
        (PathBuf::from(".whale/agents/test.md"), TEST_AGENT),
        (PathBuf::from(".whale/agents/security.md"), SECURITY_AGENT),
    ];

    if args.dry_run {
        println!("Whale would initialize {}", cwd.display());
        for (path, _) in files {
            let status = if cwd.join(&path).exists() && !args.force {
                "preserve"
            } else if cwd.join(&path).exists() {
                "replace"
            } else {
                "create"
            };
            println!("  {status:8} {}", path.display());
        }
        return Ok(());
    }

    let mut created = 0usize;
    let mut replaced = 0usize;
    let mut preserved = 0usize;
    for (relative, content) in files {
        let path = cwd.join(&relative);
        match write_owned_file(&path, content, args.force)
            .with_context(|| format!("initialize {}", relative.display()))?
        {
            WriteOutcome::Created => {
                created += 1;
                println!("  create   {}", relative.display());
            }
            WriteOutcome::Replaced => {
                replaced += 1;
                println!("  replace  {}", relative.display());
            }
            WriteOutcome::Preserved => {
                preserved += 1;
                println!("  preserve {}", relative.display());
            }
        }
    }

    println!();
    println!("Whale initialized: {created} created, {replaced} replaced, {preserved} preserved");
    if preserved > 0 && !args.force {
        println!(
            "Existing files were left untouched. Pass --force only if you intend to replace them."
        );
    }
    Ok(())
}

fn write_owned_file(path: &Path, content: &str, force: bool) -> Result<WriteOutcome> {
    if path.exists() {
        if !force {
            return Ok(WriteOutcome::Preserved);
        }
        fs::write(path, content)?;
        return Ok(WriteOutcome::Replaced);
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    match OpenOptions::new().write(true).create_new(true).open(path) {
        Ok(mut file) => {
            file.write_all(content.as_bytes())?;
            file.sync_all()?;
            Ok(WriteOutcome::Created)
        }
        Err(error) if error.kind() == ErrorKind::AlreadyExists && !force => {
            Ok(WriteOutcome::Preserved)
        }
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_existing_files_without_force() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("WHALE.md");
        fs::write(&path, "user content").unwrap();
        assert_eq!(
            write_owned_file(&path, WHALE_MD, false).unwrap(),
            WriteOutcome::Preserved
        );
        assert_eq!(fs::read_to_string(path).unwrap(), "user content");
    }

    #[test]
    fn force_replaces_only_the_exact_owned_file() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join(".whale/config.toml");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "old").unwrap();
        assert_eq!(
            write_owned_file(&path, CONFIG_TOML, true).unwrap(),
            WriteOutcome::Replaced
        );
        assert_eq!(fs::read_to_string(path).unwrap(), CONFIG_TOML);
    }
}
