//! Runs the Python scenarios of `tests/python_uncertain/check.py` against the C library.
//! Scenarios (Given / When / Then): plain call unchanged; value equals plain; variance matches
//! `tests/data/uncertain_reference.tsv`; x minus x style; `near_limit`; corner and jump; invalid
//! input; stub overload order. The test needs `python3` and builds the C library if it is missing.
mod tool_present;
use std::path::PathBuf;
use std::process::Command;
use tool_present::tool_present;

fn run() -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lib = root.join("target/release/libricemath_ht_hx_capi.so");
    if !lib.is_file() {
        let status = Command::new("cargo")
            .args(["build", "--release", "--offline", "--locked", "-j", "2"])
            .args(["-p", "ricemath-ht-hx-capi"])
            .current_dir(&root)
            .status()
            .expect("cargo runs");
        assert!(status.success(), "the C library builds");
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(root.join("tests/python_uncertain/check.py"))
        .arg(&root)
        .env("RICEMATH_HT_HX_LIB", &lib)
        .output()
        .expect("python3 runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        out.status.success(),
        "{text}\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
    text
}

#[test]
fn python_uncertain_scenarios_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    let text = run();
    for name in [
        "python_uncertain_plain: plain call unchanged",
        "python_uncertain_value: value equals plain",
        "python_uncertain_variance: variance matches reference",
        "python_uncertain_correlation: x minus x style",
        "python_uncertain_warning: near_limit",
        "python_uncertain_seam: corner",
        "python_uncertain_seam: jump",
        "python_uncertain_errors: invalid input",
        "python_uncertain_stub: stub overload order",
    ] {
        assert!(
            text.contains(&format!("PASS {name}")),
            "{name} missing in:\n{text}"
        );
    }
}
