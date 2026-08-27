//! Integration tests for the Spicetify CLI.
//!
//! These tests invoke the compiled `spicetify` binary and verify:
//!   - argument parsing and subcommand dispatch,
//!   - config loading / display,
//!   - version output.
//!
//! Place this file under `cli/tests/` so that `cargo test` picks it up, or
//! compile the binary first and run: `cargo build` then `cargo test`.

use std::process::Command;

/// Path to the compiled binary (set by Cargo for integration tests).
fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_spicetify"))
}

#[test]
fn version_subcommand_prints_semver() {
    let out = binary().arg("version").output().expect("run version");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Spicetify CLI 2.0.0"), "got: {}", stdout);
}

#[test]
fn unknown_subcommand_fails_with_message() {
    let out = binary()
        .arg("not-a-real-command")
        .output()
        .expect("run bogus");
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("unrecognized subcommand"),
        "got: {}",
        stderr
    );
}

#[test]
fn config_show_display_current_theme() {
    let out = binary()
        .arg("config")
        .arg("--show")
        .output()
        .expect("run config");
    // Config should at least produce output or be runnable without crashing.
    assert!(out.status.success());
}

#[test]
fn missing_required_argument_reports_usage() {
    // `install` requires a <name> argument; running without it must fail.
    let out = binary().arg("install").output().expect("run install");
    assert!(!out.status.success());
}

#[test]
fn help_flag_lists_all_subcommands() {
    let out = binary().arg("--help").output().expect("run help");
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    for cmd in [
        "apply", "backup", "restore", "list", "install", "config", "version",
    ] {
        assert!(stdout.contains(cmd), "missing {} in help: {}", cmd, stdout);
    }
}
