//! Packages carry the licence texts of the crates they compile in.
//!
//! Given the root licence files, when packages are built, then each package carries them.
//! This project has no pytest, so the scenario "Built packages carry the root licence files"
//! is proved by these Rust tests instead of a feature file.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const FILES: [&str; 3] = ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn scratch(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("hx-licence-{tag}-{}-{nanos}", std::process::id()));
    fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

// The unpacked source package has no tools/ or python/ folders; its tests skip the repository checks.
fn in_repository() -> bool {
    root().join("tools/gate.sh").is_file()
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
}

// The shell script and the file modes exist only on Unix; Windows runs the other tests.
#[cfg(unix)]
// Given a fake maturin that refuses any licence copy in its folder, when build_sdist.sh runs,
// then the script moves the copies aside, the archive is written, and the copies are back.
#[test]
fn build_sdist_has_no_copies_while_maturin_runs_and_restores_them() {
    if !in_repository() {
        return;
    }
    let root = root();
    let python = root.join("python");
    let fake = scratch("fake");
    let script = fake.join("fake-maturin.sh");
    fs::write(
        &script,
        "#!/bin/sh\n\
         for f in LICENSE-MIT LICENSE-APACHE NOTICE; do\n\
           if [ -e \"$f\" ]; then echo \"copy present: $f\" >&2; exit 3; fi\n\
         done\n\
         mkdir -p \"$3\" && : > \"$3/pyrmathhthx-0.1.2.tar.gz\"\n",
    )
    .expect("write fake maturin");
    let mut perms = fs::metadata(&script)
        .expect("stat fake maturin")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut perms, 0o755);
    fs::set_permissions(&script, perms).expect("make fake maturin executable");

    // Given copies in python/ (as the wheel step leaves them), when the script runs.
    let created: Vec<&str> = FILES
        .iter()
        .copied()
        .filter(|name| !python.join(name).exists())
        .collect();
    for name in FILES {
        if !python.join(name).exists() {
            fs::copy(root.join(name), python.join(name)).expect("copy licence file");
        }
    }

    let out = fake.join("out");
    let result = Command::new("bash")
        .arg(root.join("tools/python/build_sdist.sh"))
        .arg(&out)
        .env("MATURIN", script.as_os_str())
        .current_dir(&root)
        .output()
        .expect("run build_sdist.sh");

    // Then the fake maturin saw no copy, the archive exists, and the copies are back.
    let stderr = String::from_utf8_lossy(&result.stderr).into_owned();
    assert!(result.status.success(), "build_sdist.sh failed: {stderr}");
    assert!(out.join("pyrmathhthx-0.1.2.tar.gz").is_file());
    for name in FILES {
        let copy = python.join(name);
        assert!(copy.is_file(), "{name} is not back in python/");
        assert_eq!(
            fs::read(&copy).expect("copy"),
            fs::read(root.join(name)).expect("root"),
            "{name} in python/ differs from the root file"
        );
    }

    for name in created {
        fs::remove_file(python.join(name)).expect("remove the copy this test made");
    }
    fs::remove_dir_all(&fake).expect("remove scratch");
}

// Given the gate and the sdist job, when they build the source package, then both call the script
// and neither copies the licence files into python/ first.
#[test]
fn gate_and_sdist_job_use_the_script_without_copying() {
    if !in_repository() {
        return;
    }
    let root = root();
    let gate = read_text(&root.join("tools/gate.sh"));
    assert!(gate.contains("bash tools/python/build_sdist.sh target/sdist-out"));
    assert!(
        !gate.contains("PYTHONDONTWRITEBYTECODE=1 maturin sdist"),
        "gate still calls maturin sdist directly"
    );
    let workflow = read_text(&root.join(".github/workflows/wheels.yml"));
    assert!(workflow.contains("bash tools/python/build_sdist.sh sdist-out"));
    for line in workflow.lines() {
        assert!(
            !(line.contains("sdist") && line.contains("cp ")),
            "sdist job copies files: {line}"
        );
    }
}

// Given the root NOTICE, when the packages are checked, then NOTICE is current and each copy
// in a package folder equals its root file.
#[test]
fn notice_is_current_and_copies_equal_the_root_files() {
    if !in_repository() {
        return;
    }
    let root = root();
    let check = Command::new("python3")
        .args(["-I", "tools/third_party_notices.py", "--check"])
        .current_dir(&root)
        .output()
        .expect("run the NOTICE check");
    assert!(
        check.status.success(),
        "NOTICE is old: {}",
        String::from_utf8_lossy(&check.stdout)
    );
    for folder in ["python", "go", "wasm/js"] {
        for name in FILES {
            let copy = root.join(folder).join(name);
            if copy.is_file() {
                assert_eq!(
                    fs::read(&copy).expect("copy"),
                    fs::read(root.join(name)).expect("root"),
                    "{folder}/{name} differs from the root file"
                );
            }
        }
    }
}

// Given libm is MIT only, when NOTICE names it, then the first part says MIT and not "MIT OR Apache".
#[test]
fn notice_names_libm_as_mit_only() {
    let notice = read_text(&root().join("NOTICE"));
    let line = notice
        .lines()
        .find(|l| l.contains("libm (Rust crate)"))
        .expect("libm entry in NOTICE");
    assert!(line.contains("MIT (its Cargo.toml says so)"), "{line}");
    assert!(!line.contains("Apache"), "{line}");
}

// Given wheel workflows, when a build step lacks licence staging or checking, then the workflow gate rejects it.
#[test]
fn wheel_workflow_requires_staging_and_archive_checks() {
    if !in_repository() {
        return;
    }
    let root = root();
    let checker = root.join("tools/check_wheels_workflow.py");
    let workflow = read_text(&root.join(".github/workflows/wheels.yml"));
    let run = |text: &str| {
        let dir = scratch("workflow");
        let path = dir.join("wheels.yml");
        fs::write(&path, text).expect("workflow text");
        let helper = format!(
            "import sys; sys.path.insert(0, {tools:?}); import check_wheels_workflow as c; \
             c.WORKFLOW = __import__('pathlib').Path({path:?}); \
             errors = c.check(open({path:?}, encoding='utf-8').read()); \
             print('\\n'.join(errors)); sys.exit(bool(errors))",
            tools = root.join("tools").to_string_lossy(),
            path = path.to_string_lossy(),
        );
        let result = Command::new("python3")
            .args(["-I", "-c", &helper])
            .current_dir(&root)
            .output()
            .expect("run workflow checker");
        fs::remove_dir_all(dir).expect("remove scratch");
        result
    };
    let baseline = Command::new("python3")
        .args(["-I", checker.to_str().expect("checker path"), "--self-test"])
        .current_dir(&root)
        .output()
        .expect("run checker self-test");
    assert!(
        baseline.status.success(),
        "{}",
        String::from_utf8_lossy(&baseline.stderr)
    );

    let missing_stage = workflow.replacen("bash tools/python/stage_licences.sh", "true", 1);
    let rejected = run(&missing_stage);
    assert!(!rejected.status.success(), "missing staging was accepted");
    assert!(String::from_utf8_lossy(&rejected.stdout).contains("maturin build step"));

    let missing_check = workflow.replacen(
        "python -I tools/python/check_wheel_licences.py wheelhouse",
        "true",
        3,
    );
    let rejected = run(&missing_check);
    assert!(
        !rejected.status.success(),
        "missing wheel check was accepted"
    );
}
