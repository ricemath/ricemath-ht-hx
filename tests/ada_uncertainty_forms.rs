//! Tests of the Measured forms of the other C functions: the coverage checker, the width of the
//! gradient and the plain declarations. The value and gradient replay is in
//! `ada/tests/measured_forms_tests.adb`. Scenarios: `tests/features/ada_uncertainty_forms.feature`.
mod tool_present;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).expect("file is readable")
}

// Given ada/ after this row, When the checker runs without --half, Then it exits 0 and prints
// no name.
#[test]
fn checker_is_clean() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_ada_uncertainty.py"))
        .output()
        .expect("python3 runs");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
    assert_eq!(out.status.code(), Some(0));
}

// Given ua_from_temperatures and the functions with six inputs, When the gradient type is read,
// Then Max_Inputs holds one entry for each input.
#[test]
fn gradient_holds_each_input() {
    let m = read("ada/src/ricemath_measured.ads");
    assert!(m.contains("Max_Inputs : constant := 6;"));
    let l = read("ada/src/ricemath_measured_lmtd_arrangement.ads").to_lowercase();
    assert!(l.contains("function ua_from_temperatures"));
    let flat = l.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(flat.contains("duty : measured"));
}

// Given the four functions with more than one output, When the specifications are read, Then
// each returns one Measured_Result for each output.
#[test]
fn multi_output_forms_return_each_output() {
    let all = [
        "ada/src/ricemath_measured_rating.ads",
        "ada/src/ricemath_measured_crossflow_mixed.ads",
        "ada/src/ricemath_measured_lmtd_arrangement.ads",
    ]
    .iter()
    .map(|p| read(p).to_lowercase())
    .collect::<String>();
    for n in [
        "rate",
        "counterflow_temperatures_at",
        "parallel_flow_temperatures_at",
        "crossflow_both_mixed_peak",
        "p_and_r",
    ] {
        let at = all.find(&format!("function {n}")).expect(n);
        let tail = &all[at..];
        let end = tail[8..].find("function ").map_or(tail.len(), |e| e + 8);
        assert!(tail[..end].contains("return measured_results"), "{n}");
    }
}

// Given the plain functions, When their specifications are read, Then they hold no Measured type:
// the Measured forms live in packages of their own and the plain calls keep their text.
#[test]
fn plain_packages_do_not_change() {
    for f in [
        "ricemath_shell_jx",
        "ricemath_rating",
        "ricemath_correction",
        "ricemath_shell_tube",
        "ricemath_lmtd",
        "ricemath_crossflow_mixed",
        "ricemath_crossflow_unmixed",
        "ricemath_crossflow_inverse",
    ] {
        let text = read(&format!("ada/src/{f}.ads"));
        assert!(!text.contains("Measured"), "{f}");
    }
    let st = read("ada/src/ricemath_shell_tube.ads");
    assert!(st.contains("(Ntu, Cr : Real; Shell_Passes : Count) return Result;"));
}
