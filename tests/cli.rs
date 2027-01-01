//! Runs the real binary, as a user does.

use std::process::{Command, Output};

fn cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_my-project"))
        .args(args)
        .output()
        .expect("the binary runs")
}

#[test]
fn greets() {
    assert_eq!(cli(&["Ada"]).stdout, b"Hello, Ada!\n");
    assert_eq!(cli(&["--loud", "Ada"]).stdout, b"HELLO, ADA!\n");
}

#[test]
fn explains_wrong_usage_on_stderr() {
    let output = cli(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Usage: my-project"));
}
