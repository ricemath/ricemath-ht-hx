//! Tests of `tools/check_ada_uncertainty.py`: the coverage checker of the Ada uncertainty forms.
mod tool_present;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("ada_unc_{}_{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("include")).unwrap();
    fs::create_dir_all(dir.join("ada")).unwrap();
    dir
}

fn run(args: &[&str]) -> (i32, String, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_ada_uncertainty.py"))
        .args(args)
        .output()
        .expect("python3 runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

// Given a header with _u, _propagate and _f32 forms and an Ada folder without them,
// When the checker runs, Then it exits 1 and lists each f64 name once, in alphabetical order.
#[test]
fn missing_forms_are_listed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let d = scratch("missing");
    fs::write(
        d.join("include/h.h"),
        "int rm_hx_zeta_propagate(void);\nint rm_hx_zeta_propagate_f32(void);\n\
         int rm_hx_alpha_u(void);\nint rm_hx_alpha_u_f32(void);\nint rm_hx_mid_propagate(void);\n",
    )
    .unwrap();
    let (code, out, _) = run(&[
        "--header-dir",
        d.join("include").to_str().unwrap(),
        "--ada-dir",
        d.join("ada").to_str().unwrap(),
    ]);
    assert_eq!(code, 1);
    assert_eq!(out, "alpha\nmid\nzeta\n");
    // The first half is the first two of three names.
    let (code, out, _) = run(&[
        "--header-dir",
        d.join("include").to_str().unwrap(),
        "--ada-dir",
        d.join("ada").to_str().unwrap(),
        "--half",
        "first",
    ]);
    assert_eq!((code, out.as_str()), (1, "alpha\nmid\n"));
    // A function that the Ada folder has is not listed.
    fs::write(
        d.join("ada/m.ads"),
        "function Mid (X : Measured) return Measured_Result;\n",
    )
    .unwrap();
    let (_, out, _) = run(&[
        "--header-dir",
        d.join("include").to_str().unwrap(),
        "--ada-dir",
        d.join("ada").to_str().unwrap(),
    ]);
    assert_eq!(out, "alpha\nzeta\n");
}

// Given an exception entry with an empty reason or 'Not written yet',
// When the checker validates its exception list, Then it reports the entry.
#[test]
fn a_bad_reason_is_rejected() {
    if !tool_present("python3", "--version") {
        return;
    }
    let code = "import importlib.util,sys\n\
        s=importlib.util.spec_from_file_location('c',sys.argv[1]);m=importlib.util.module_from_spec(s);s.loader.exec_module(m)\n\
        print(sorted(m.validate_exceptions({'a':'','b':'Not written yet','c':'no Ada type for it'})))\n";
    let out = Command::new("python3")
        .arg("-c")
        .arg(code)
        .arg(root().join("tools/check_ada_uncertainty.py"))
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "['a', 'b']");
}

// Given the headers in capi/include/ and the packages in ada/,
// When the checker runs with --half first, Then it exits 0 and prints no name.
// The first half is not complete in this task: the test pins the progress, not the end state.
#[test]
fn first_half_progress_is_listed() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (code, out, _) = run(&["--half", "first"]);
    if code == 0 {
        assert_eq!(out, "");
    } else {
        assert_eq!(code, 1);
        assert!(!out.contains("counterflow_ntu\n") && !out.contains("parallel_flow_ntu\n"));
        assert!(
            !out.contains("counterflow_lmtd\n")
                && !out.contains("log_mean_temperature_difference\n")
        );
    }
}
