//! COBOL `-U` entries: `tests/features/cobol_uncertain.feature` (Given / When / Then).
//!
//! The test compiles the COBOL programs with `GnuCOBOL` (`cobc`) against the C library. It needs
//! `cargo build --release -p ricemath-ht-hx-capi` first (the gate does that); without `cobc` or the
//! library it says so and passes nothing silently.
mod tool_present;
use std::path::PathBuf;
use std::process::Command;
use tool_present::tool_present;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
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

/// Compiles one COBOL program and runs it; None when `cobc` or the library is missing.
fn build_and_run(source: &str, name: &str) -> Option<String> {
    let lib = root().join("target/release/libricemath_ht_hx_capi.a");
    if !tool_present("cobc", "--version") || !lib.exists() {
        eprintln!("SKIP: cobc or {} is missing", lib.display());
        return None;
    }
    let dir = root().join("target/cobol-uncertain");
    std::fs::create_dir_all(&dir).expect("scratch folder");
    let exe = dir.join(name);
    run(Command::new("cobc")
        .args(["-x", "-free", "-fstatic-call"])
        .arg("-I")
        .arg(root().join("cobol/copy"))
        .arg("-I")
        .arg(root().join("cobol/test"))
        .arg("-o")
        .arg(&exe)
        .arg(root().join(source))
        .arg(lib)
        .args(["-ldl", "-lpthread", "-lm"]));
    Some(run(&mut Command::new(exe)))
}

/// Given the generator, when it runs in check mode, then the generated files are current.
#[test]
fn generated_files_are_current() {
    if !tool_present("python3", "--version") {
        return;
    }
    run(Command::new("python3")
        .args(["-I", "cobol/tools/gen_cobol.py", "--check"])
        .current_dir(root()));
}

/// Given each in-scope function of docs/uncertainty-scope.md, when the copybook is read, then it
/// has the -U entry, and the entry calls the C function with the ending _propagate.
#[test]
fn every_in_scope_function_has_an_entry() {
    let scope = std::fs::read_to_string(root().join("docs/uncertainty-scope.md")).unwrap();
    let calls = std::fs::read_to_string(root().join("cobol/copy/RMHXUCALL.cpy")).unwrap();
    let mut count = 0;
    for line in scope.lines().filter(|l| l.contains("| in scope |")) {
        let name = line.split('`').nth(1).expect("function name");
        let entry = format!("RM-HX-{}-U. ", name.replace('_', "-").to_uppercase());
        assert!(calls.contains(&entry), "no entry for {name}");
        assert!(
            calls.contains(&format!("CALL \"rm_hx_{name}_propagate\" USING")),
            "no _propagate call for {name}"
        );
        count += 1;
    }
    assert_eq!(count, 50, "in-scope functions");
}

/// Given the reference table, `near_limit` and bad inputs, when the COBOL test program runs, then
/// every gradient agrees, the value has the bits of the plain result, the note names the input and
/// the status names `std_dev` for a negative, infinite or NaN `std_dev`.
#[test]
fn reference_notes_and_errors() {
    let Some(text) = build_and_run("cobol/test/uncertain.cob", "uncertain") else {
        return;
    };
    assert!(
        text.contains("replayed +0000000131 rows, +0000000000 failures"),
        "{text}"
    );
}

/// Given the example programs, when they are compiled, then the old one gives its old output and
/// the new one shows the plain call, the uncertain call, the `near_limit` note and the error.
#[test]
fn examples_compile_and_run() {
    let Some(old) = build_and_run("cobol/example/rate-exchanger.cob", "rate-exchanger") else {
        return;
    };
    assert!(
        old.starts_with("duty 118.368049 W\nhot outlet 40.815975 C\n"),
        "{old}"
    );
    assert!(old.contains("error: invalid_input, input ntu"), "{old}");
    let new = build_and_run(
        "cobol/example/uncertain-exchanger.cob",
        "uncertain-exchanger",
    )
    .expect("tools present");
    assert!(new.starts_with("plain effectiveness 0.690785\neffectiveness 0.690785 +/- 0.010742\n"));
    assert!(
        new.contains("note: near_limit: input position 0 (input ntu)"),
        "{new}"
    );
    assert!(new.contains("error, status"), "{new}");
}

/// Given the package version, when the public COBOL paragraph is called twice,
/// then both calls return the same nonempty C string with that version.
#[test]
fn version_matches_package() {
    let Some(text) = build_and_run("cobol/test/version.cob", "version") else {
        return;
    };
    assert_eq!(text.trim(), env!("CARGO_PKG_VERSION"));
}
