//! Exit codes and error messages of the `rulebook` binary that do not need a
//! host. The scenarios job in CI runs the binary against the real host.

use std::{path::PathBuf, process::Command};

fn rulebook() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_rulebook"));
    command
        .env_remove("RULEBOOK_HOST")
        .env_remove("RULEBOOK_WASM_DIR");
    command
}

fn scenario(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("scenarios")
        .join(name)
}

fn temp_file(name: &str, contents: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("rulebook-cli-{}-{name}", std::process::id()));
    std::fs::write(&path, contents).unwrap();
    path
}

#[test]
fn a_missing_host_is_a_configuration_error() {
    let output = rulebook()
        .args(["simulate", "--wasm-dir", ".", "--host"])
        .arg(std::env::temp_dir().join("no-such-rulebook-host"))
        .arg(scenario("fund.yaml"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("could not start"), "{stderr}");
    assert!(output.stdout.is_empty());
}

#[test]
fn a_missing_scenario_is_a_configuration_error() {
    let output = rulebook()
        .args(["simulate", "--wasm-dir", ".", "--host", "unused"])
        .arg(scenario("no-such-scenario.yaml"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("no-such-scenario.yaml"));
}

#[test]
fn invalid_yaml_is_rejected_before_the_host_starts() {
    let path = temp_file("invalid.yaml", "name: [unclosed\n");
    // The host path does not exist, so reaching it would report "could not start".
    let output = rulebook()
        .args(["simulate", "--wasm-dir", ".", "--host"])
        .arg(std::env::temp_dir().join("no-such-rulebook-host"))
        .arg(&path)
        .output()
        .unwrap();
    std::fs::remove_file(&path).ok();
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!stderr.contains("could not start"), "{stderr}");
}

#[test]
fn the_wasm_directory_is_required() {
    let output = rulebook()
        .args(["simulate"])
        .arg(scenario("fund.yaml"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("--wasm-dir"));
}
