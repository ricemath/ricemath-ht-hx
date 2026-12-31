//! Tests of the Ada uncertainty coverage step of the gate and of the user page docs/ada.md.
//! Scenarios: `tests/features/ada_uncertainty_gate.feature` and `tests/features/ada_uncertainty_docs.feature`
//! (documentation of the Given / When / Then text; this project has no pytest-bdd).
mod tool_present;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).expect("file is readable")
}

fn checker(ada_dir: &Path) -> (i32, String) {
    let out = Command::new("python3")
        .arg("-I")
        .arg(root().join("tools/check_ada_uncertainty.py"))
        .arg("--ada-dir")
        .arg(ada_dir)
        .output()
        .expect("python3 runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for e in fs::read_dir(from).unwrap() {
        let e = e.unwrap();
        let dest = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &dest);
        } else if e.path().extension().is_some_and(|x| x == "ads") {
            fs::copy(e.path(), dest).unwrap();
        }
    }
}

// Scenario 'The gate step passes on full coverage'.
// Given the finished ada/, When the coverage step runs, Then it exits 0 and prints no name.
#[test]
fn the_gate_step_passes_on_full_coverage() {
    if !tool_present("python3", "--version") {
        return;
    }
    let (code, out) = checker(&root().join("ada"));
    assert_eq!((code, out.as_str()), (0, ""));
}

// Scenario 'A removed form fails the check'.
// Given a temporary copy of ada/ with one form taken out, When the checker runs on the copy,
// Then it exits with a code that is not 0 and prints the name of that function.
#[test]
fn a_removed_form_fails_the_check() {
    if !tool_present("python3", "--version") {
        return;
    }
    let tmp = std::env::temp_dir().join(format!("ada_gate_{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    copy_dir(&root().join("ada/src"), &tmp);
    let file = tmp.join("ricemath_measured_lmtd.ads");
    let text = fs::read_to_string(&file).unwrap();
    // Take out every Counterflow_Lmtd declaration (it has two overloads).
    let kept: Vec<&str> = text
        .split(';')
        .filter(|d| !d.contains("function Counterflow_Lmtd"))
        .collect();
    assert!(
        kept.len() < text.split(';').count(),
        "the form is in the copy"
    );
    fs::write(&file, kept.join(";")).unwrap();
    let (code, out) = checker(&tmp);
    let _ = fs::remove_dir_all(&tmp);
    assert_ne!(code, 0);
    assert!(
        out.lines().any(|l| l == "counterflow_lmtd"),
        "output: {out}"
    );
}

// Scenario 'The gate runs the coverage check'.
// Given tools/gate.sh, When the test examines its steps, Then the checker is a step without --half
// that fails the gate, and the last line of the file is the GATE GREEN print.
#[test]
fn the_gate_runs_the_coverage_check() {
    let gate = read("tools/gate.sh");
    let line = gate
        .lines()
        .find(|l| l.starts_with("python3") && l.contains("tools/check_ada_uncertainty.py"))
        .expect("the gate runs the checker");
    assert!(
        !line.contains("--half") && !line.contains("--plain"),
        "{line}"
    );
    assert!(line.contains("|| fail"), "a failure stops the gate: {line}");
    assert!(
        gate.trim_end()
            .lines()
            .last()
            .unwrap()
            .contains("GATE GREEN")
    );
}

// Scenario 'The gate requires gprbuild for Ada checks'.
// Given tools/gate.sh, When its Ada build and test branches are examined, Then missing gprbuild fails by name.
#[test]
fn the_gate_requires_gprbuild_for_ada_checks() {
    let gate = read("tools/gate.sh");
    assert!(gate.contains("required tool gprbuild must be installed for the Ada library build"));
    assert!(gate.contains("required tool gprbuild must be installed for the Ada AUnit tests"));
    assert!(gate.contains("required tool gprbuild must be installed for the Ada example"));
    assert!(!gate.contains("SKIPPED: gprbuild"));
    assert!(!gate.contains("SKIPPED: AUnit"));
}

// Scenario 'The Ada gate fails when gprbuild is missing'.
// Given a PATH without gprbuild, When the Ada build branch runs, Then it exits nonzero and names gprbuild.
#[test]
fn missing_gprbuild_fails_the_ada_gate_branch() {
    let dir = std::env::temp_dir().join(format!("ada_no_gprbuild_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let gate = read("tools/gate.sh");
    let start = gate
        .find("step \"Ada: build with warnings as errors (ada/)\"")
        .expect("the gate builds the Ada library");
    let end = gate[start..]
        .find("\nstep ")
        .expect("another gate step follows the Ada library build")
        + start;
    let branch = &gate[start..end];
    let script = format!(
        "set -eu\nstep() {{ :; }}\nfail() {{ echo \"gate: ERROR: $1\" >&2; exit 1; }}\n{branch}\n"
    );
    let out = Command::new("/bin/bash")
        .arg("-c")
        .arg(script)
        .env("PATH", &dir)
        .output()
        .expect("bash runs");
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let text = String::from_utf8_lossy(&out.stderr);
    assert!(text.contains("gprbuild"), "output: {text}");
}

// Scenario 'The page names each function'.
// Given docs/ada.md, When it is compared with the functions the checker finds, Then each one is named.
#[test]
fn the_page_names_each_function() {
    if !tool_present("python3", "--version") {
        return;
    }
    let page = read("docs/ada.md");
    let start = page
        .find("## Numbers with an uncertainty")
        .expect("section");
    let section = &page[start..];
    let end = section.find("\n## Release notes").expect("next section");
    let section = &section[..end];
    let out = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg("import sys;sys.path.insert(0,'tools');import check_ada_uncertainty as c;print('\\n'.join(c.header_functions('capi/include')))")
        .current_dir(root())
        .output()
        .unwrap();
    let names = String::from_utf8(out.stdout).unwrap();
    assert!(names.lines().count() >= 50);
    for n in names.lines() {
        let ada: Vec<String> = n
            .split('_')
            .map(|w| {
                let mut c = w.chars();
                c.next()
                    .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
                    .unwrap_or_default()
            })
            .collect();
        let ada = ada.join("_").replace("Ua", "UA");
        let want = format!("`{}`", ada.replace("UA", "Ua"));
        assert!(section.contains(&want), "page lacks {want}");
    }
}

// Scenario 'The examples run'.
// Given the plain and the uncertainty example, When compiled and run, Then the output is the page text.
#[test]
fn the_examples_run() {
    if !tool_present("gprbuild", "--version") {
        let gate = read("tools/gate.sh");
        assert!(gate.contains("required tool gprbuild must be installed for the Ada example"));
        return;
    }
    let obj = std::env::temp_dir().join(format!("ada_ex_{}", std::process::id()));
    let st = Command::new("gprbuild")
        .args(["-q", "-P", "ada/examples/hx_example.gpr"])
        .env("RICEMATH_ADA_OBJ", &obj)
        .current_dir(root())
        .status()
        .unwrap();
    assert!(st.success());
    let run = |name: &str| {
        let o = Command::new(obj.join("bin").join(name)).output().unwrap();
        String::from_utf8(o.stdout).unwrap().trim_end().to_string()
    };
    let page = read("docs/ada.md");
    let block = |marker: &str| {
        let i = page.find(marker).expect("marker");
        let rest = &page[i + marker.len()..];
        let a = rest.find("```text\n").unwrap() + 8;
        let b = rest[a..].find("```").unwrap();
        rest[a..a + b].trim_end().to_string()
    };
    assert_eq!(
        run("hx_uncertain_example_main"),
        block("<!-- output of ada/examples/hx_uncertain_example_main.adb -->")
    );
    assert_eq!(
        run("hx_example_main"),
        block("<!-- output of ada/examples/hx_example.adb -->")
    );
    let _ = fs::remove_dir_all(&obj);
}

// Scenario 'The generated pages are current'.
// Given the committed pages, When the page check runs, Then it passes (it reads the pages, writes none).
#[test]
fn the_generated_pages_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    let st = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(st.success());
}
