//! In Whale the inherited auto-update channel is disabled: `whale update`
//! must refuse to run whether the config is healthy or corrupt. This is
//! upstream's recovery test inverted — there is no update path to protect
//! here, so the invariant is the refusal itself, pinned for both config
//! shapes so a future update-channel reintroduction fails loudly.

use std::process::Command;

/// Resolve the whale binary: `PAGER_BINARY` under Bazel (runfiles-relative),
/// else cargo's compile-time constant for this package's `whale` bin target.
fn pager_binary() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("PAGER_BINARY") {
        return std::path::absolute(&p)
            .unwrap_or_else(|e| panic!("failed to absolutize PAGER_BINARY {p}: {e}"));
    }
    option_env!("CARGO_BIN_EXE_whale")
        .map(std::path::PathBuf::from)
        .expect("PAGER_BINARY is unset and this build is not `cargo test`")
}

fn run_update(config_toml: &str, extra_args: &[&str]) -> std::process::Output {
    let home = tempfile::tempdir().unwrap();
    std::fs::write(home.path().join("config.toml"), config_toml).unwrap();
    Command::new(pager_binary())
        .arg("update")
        .args(extra_args)
        .env_clear()
        .env("HOME", home.path())
        .env("WHALE_HOME", home.path())
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .output()
        .expect("spawn whale update")
}

#[test]
fn update_command_is_disabled_for_healthy_and_corrupt_configs() {
    let healthy = run_update("[cli]\n", &["--check", "--json"]);
    let corrupt = run_update("this is not toml {{{[[[", &[]);

    for (label, out) in [("healthy", &healthy), ("corrupt", &corrupt)] {
        assert!(
            !out.status.success() && out.status.code().is_some(),
            "{label} config: whale update must refuse to run and exit normally, not crash\n\
             status: {:?}\nstdout:\n{}\nstderr:\n{}",
            out.status,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("update"),
            "{label} config: the refusal must name the disabled update path\nstderr:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}
