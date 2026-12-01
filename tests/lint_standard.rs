//! Repository lint policy regression tests.
use std::process::Command;

/// Given the lint standard, when checked and mutation-tested, then it passes.
#[test]
fn lint_standard_and_rejected_mutations() {
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3 must run the lint policy self-test");
    assert!(result.success());
}
