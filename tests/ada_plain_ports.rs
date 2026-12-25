//! Tests of the plain Ada ports: the coverage list (`tools/check_ada_uncertainty.py --plain`)
//! and the declarations of the Ada plain functions. The value and error replay is in
//! `ada/tests/plain_ports_tests.adb`. Scenarios: `tests/features/ada_plain_ports.feature`.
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

// Given the C header and ada/, When the checker lists the functions with no plain Ada function,
// Then the list is empty and the exit code is 0.
#[test]
fn each_function_has_a_plain_ada_function() {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_ada_uncertainty.py"))
        .arg("--plain")
        .output()
        .expect("python3 runs");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "");
    assert_eq!(out.status.code(), Some(0));
}

// Given the 17 functions of this row, When the specifications are read, Then each name is declared
// as a function that does not return a Measured_Result.
#[test]
fn new_ports_are_declared_plain() {
    let all: String = [
        "ada/src/ricemath_shell_jx.ads",
        "ada/src/ricemath_rating.ads",
        "ada/src/ricemath_correction.ads",
    ]
    .iter()
    .map(|p| read(p))
    .collect::<Vec<_>>()
    .join("\n")
    .to_lowercase();
    for n in [
        "shell_f_p",
        "shell_f_ntu1",
        "shell_f_correction_factor",
        "shell_j_p",
        "shell_j_ntu1",
        "shell_j_correction_factor",
        "shell_j2_p",
        "shell_j2_ntu1",
        "shell_j2_correction_factor",
        "shell_x_p",
        "shell_x_ntu1",
        "shell_x_correction_factor",
        "ntu",
        "size_ua",
        "crossflow_both_mixed_correction_factor",
        "counterflow_temperatures_at",
        "parallel_flow_temperatures_at",
    ] {
        assert!(all.contains(&format!("function {n}")), "missing {n}");
    }
    assert!(!all.contains("measured_result"));
}

// Given the plain functions that existed before this row, When their declarations are read,
// Then each one is still in its specification with the same parameters.
#[test]
fn existing_plain_calls_do_not_change() {
    let st = read("ada/src/ricemath_shell_tube.ads");
    assert!(st.contains("(Ntu, Cr : Real; Shell_Passes : Count) return Result;"));
    assert!(st.contains("(Effectiveness, Cr : Real; Shell_Passes : Count) return Result;"));
    let corr = read("ada/src/ricemath_correction.ads");
    assert!(corr.contains("(P, R : Real; Shell_Passes : Natural) return Result;"));
    assert!(corr.contains("(A : Ricemath_Ht_Hx.Arrangement; P, R : Real) return Result;"));
    let rating = read("ada/src/ricemath_rating.ads");
    assert!(
        rating
            .contains("(Layout : Ricemath_Ht_Hx.Arrangement; Ntu, Cr : Real) return Types.Result;")
    );
    assert!(
        rating.contains("T_Hot_In, T_Cold_In, C_Hot, C_Cold, Ua : Real) return Rating_Result;")
    );
    let inv = read("ada/src/ricemath_flow_inverse.ads");
    assert!(inv.contains("function Counterflow_Ntu (Effectiveness, Cr : Real) return Result;"));
    assert!(inv.contains("function Phase_Change_Ntu (Effectiveness : Real) return Result;"));
}
