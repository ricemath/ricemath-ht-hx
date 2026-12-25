//! Tests of the coverage step of the gate: `tools/gate.sh` runs `tools/check_ada_uncertainty.py`
//! without `--half`, and the checker finds a form that is removed from a copy of `ada/`.
//! Feature file: tests/features/ada_uncertainty_gate.feature.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn checker(args: &[&str]) -> (i32, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_ada_uncertainty.py"))
        .args(args)
        .output()
        .expect("python3 runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else if entry.path().extension().is_some_and(|e| e == "ads") {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

// Given the finished ada/ directory, When the coverage step runs, Then it exits 0.
// The Ada forms of tasks HX-UNCERTAIN-ADA-1 and -2 are not all merged yet, so this waits for them.
#[test]
#[ignore = "waits for the remaining Ada forms of HX-UNCERTAIN-ADA-1 and HX-UNCERTAIN-ADA-2"]
fn the_gate_step_passes_on_full_coverage() {
    let (code, out) = checker(&[]);
    assert_eq!((code, out.as_str()), (0, ""));
}

// Given a temporary copy of ada/ with one form removed, When the checker runs on the copy,
// Then it exits 1 and prints the name of the removed function. The real ada/ is not changed.
#[test]
fn a_removed_form_fails_the_check() {
    let (_, real) = checker(&[]);
    assert!(!real.contains("phase_change_effectiveness"), "the form exists in ada/");
    let dir = std::env::temp_dir().join(format!("ada_gate_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    copy_dir(&root().join("ada"), &dir);
    for entry in fs::read_dir(dir.join("src")).unwrap() {
        let path = entry.unwrap().path();
        let text = fs::read_to_string(&path).unwrap();
        fs::write(&path, text.replace("Phase_Change_Effectiveness", "Removed_Form")).unwrap();
    }
    let (code, out) = checker(&["--ada-dir", dir.to_str().unwrap()]);
    let _ = fs::remove_dir_all(&dir);
    assert_eq!(code, 1);
    assert!(out.lines().any(|l| l == "phase_change_effectiveness"), "{out}");
}

// Given tools/gate.sh, When the test reads its steps, Then the checker runs without --half in
// the Ada part, in a line of its own, under `set -e` so that a failure stops the gate.
#[test]
fn the_gate_runs_the_coverage_check() {
    let gate = fs::read_to_string(root().join("tools/gate.sh")).unwrap();
    assert!(gate.contains("set -euo pipefail"));
    let lines: Vec<&str> = gate.lines().collect();
    let hits: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].contains("check_ada_uncertainty.py"))
        .collect();
    assert_eq!(hits.len(), 2, "one step line and one command line");
    let cmd = lines[hits[1]];
    assert_eq!(cmd.trim(), "python3 -I tools/check_ada_uncertainty.py");
    assert!(!cmd.contains("--half") && !cmd.contains("||") && !cmd.contains("&&"));
    let green = lines.iter().rposition(|l| l.contains("GATE GREEN")).unwrap();
    assert!(hits[1] < green);
}
