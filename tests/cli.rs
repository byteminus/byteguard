use std::path::Path;
use std::process::Command;

#[test]
fn clean_inventory_returns_zero() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(env!("CARGO_BIN_EXE_byteguard"))
        .arg(root.join("examples/policy.tsv"))
        .arg(root.join("examples/routes-pass.tsv"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("OK: 3"));
}

#[test]
fn drift_returns_one_and_explains_change() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(env!("CARGO_BIN_EXE_byteguard"))
        .arg(root.join("examples/policy.tsv"))
        .arg(root.join("examples/routes-fail.tsv"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stdout).contains("CHANGED POST /orders"));
}

#[test]
fn unreadable_input_returns_two() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = Command::new(env!("CARGO_BIN_EXE_byteguard"))
        .arg(root.join("examples/policy.tsv"))
        .arg(root.join("examples/does-not-exist.tsv"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("byteguard:"));
}

#[test]
fn missing_arguments_returns_two() {
    let output = Command::new(env!("CARGO_BIN_EXE_byteguard"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}
