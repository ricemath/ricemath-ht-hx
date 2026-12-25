//! Fortran uncertain overloads: `tests/features/fortran_uncertain.feature` (Given / When / Then).
//!
//! The test compiles the Fortran module with gfortran and runs the Fortran test programs against
//! the C library. It needs `cargo build --release -p ricemath-ht-hx-capi` first (the gate does
//! that); without gfortran or the library it says so and passes nothing silently.
mod tool_present;
use std::path::{Path, PathBuf};
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn tools_present() -> Option<PathBuf> {
    let lib = root().join("target/release/libricemath_ht_hx_capi.a");
    let gfortran = tool_present("gfortran", "--version");
    if gfortran && lib.exists() {
        return Some(lib);
    }
    eprintln!("SKIP: gfortran or {} is missing", lib.display());
    None
}

fn run(program: &mut Command) -> String {
    let out = program.output().expect("the program starts");
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(out.status.success(), "{program:?} failed:\n{text}");
    text
}

/// Compiles the module and one test program; returns the program path.
fn build(dir: &Path, lib: &Path, test: &str) -> PathBuf {
    let flags = [
        "-std=f2018",
        "-Wall",
        "-Wextra",
        "-Werror",
        "-fimplicit-none",
        "-fcheck=all",
    ];
    let src = root().join("fortran/src");
    let mut objects = Vec::new();
    for module in ["ricemath_hx", "ricemath_hx_uncertain"] {
        let object = dir.join(format!("{module}.o"));
        run(Command::new("gfortran")
            .args(flags)
            .arg(format!("-J{}", dir.display()))
            .arg("-c")
            .arg(src.join(format!("{module}.f90")))
            .arg("-o")
            .arg(&object));
        objects.push(object);
    }
    let exe = dir.join(test);
    run(Command::new("gfortran")
        .args(flags)
        .arg(format!("-J{}", dir.display()))
        .arg(root().join(format!("fortran/test/{test}.f90")))
        .args(&objects)
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&exe));
    exe
}

fn scratch(name: &str) -> PathBuf {
    let dir = root().join("target/fortran-uncertain").join(name);
    std::fs::create_dir_all(&dir).expect("scratch folder");
    dir
}

/// Given the generator, when it runs in check mode, then the generated files are current.
#[test]
fn generated_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    run(Command::new("python3")
        .args(["-I", "tools/gen_fortran_uncertain.py", "--check"])
        .current_dir(root()));
}

/// Given measured arguments, notes and bad inputs, when the Fortran test program runs, then the
/// plain procedure is chosen for plain arguments and the notes and errors are as specified.
#[test]
fn same_names_notes_and_errors() {
    let Some(lib) = tools_present() else { return };
    let exe = build(&scratch("behavior"), &lib, "test_uncertain");
    let text = run(&mut Command::new(exe));
    assert!(text.contains("0 failures"), "{text}");
}

/// Given `tests/data/uncertain_reference.tsv`, when each Fortran uncertain call runs, then value
/// bits and gradient agree with the table, with and without the correlation matrix.
#[test]
fn reference_table_replays() {
    let Some(lib) = tools_present() else { return };
    let exe = build(&scratch("reference"), &lib, "test_uncertain_reference");
    let table = root().join("tests/data/uncertain_reference.tsv");
    let text = run(Command::new(exe).arg(table));
    assert!(text.contains(" 0 differences"), "{text}");
}
