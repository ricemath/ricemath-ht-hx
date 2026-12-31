//! Given/When/Then regression checks for the public-function documentation gate.

mod tool_present;
use std::io::Write;
use std::process::{Command, Output, Stdio};
use tool_present::tool_present;

fn check(source: &str) -> Option<Output> {
    let Ok(mut child) = Command::new("python3")
        .args([
            "-I",
            "-c",
            "import runpy, sys; m = runpy.run_path('tools/lint/check_fn_docs.py'); \
             errors = m['check_source'](sys.stdin.read()); \
             print('\\n'.join(f'input.rs:{line}: {message}' for line, message in errors)); \
             sys.exit(bool(errors))",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    else {
        eprintln!("SKIP: python3 cannot start");
        return None;
    };
    child
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    Some(child.wait_with_output().unwrap())
}

const SECTIONS: &str =
    "/// # Usage\n/// Use it.\n/// # Examples\n/// Example.\n/// # See also\n/// Related.\n";

#[test]
fn given_missing_sections_when_checked_then_each_missing_heading_is_reported() {
    if !tool_present("python3", "--version") {
        return;
    }
    for section in ["Usage", "Examples", "See also", "Errors"] {
        let docs = format!("{SECTIONS}/// # Errors\n/// Invalid input.\n")
            .replace(&format!("/// # {section}\n"), "");
        let source = format!("{docs}pub fn sample() -> Result<(), Error> {{ Ok(()) }}");
        let Some(output) = check(&source) else { return };
        assert_eq!(output.status.code(), Some(1));
        let diagnostic = String::from_utf8(output.stdout).unwrap();
        assert!(diagnostic.contains(&format!("input.rs:{}:", source.lines().count())));
        assert!(diagnostic.contains(&format!("# {section}")), "{diagnostic}");
    }
}

#[test]
fn given_complete_docs_when_checked_then_plain_and_result_functions_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    let source = format!(
        "{SECTIONS}#[inline]\npub const fn plain(value: Result<(), Error>) -> bool {{ true }}\n\
         {SECTIONS}/// # Errors\n/// Invalid input.\n\
         #[cfg_attr(feature = \"std\", inline)]\npub\nasync fn result<T>(\n value: T,\n)\n\
         -> core::result::Result<T, Error>\nwhere T: Copy {{ Ok(value) }}"
    );
    let Some(output) = check(&source) else { return };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_nonitems_and_restricted_functions_when_checked_then_they_are_ignored() {
    if !tool_present("python3", "--version") {
        return;
    }
    let Some(output) = check(
        r####"
// pub fn commented() {}
/* outer /* nested */ pub fn commented() {} */
const TEXT: &str = r###"pub fn raw_string() {}"###;
const TEXT2: &str = "pub fn string() {}";
fn private() {}
pub(crate) fn internal() {}
pub(super) fn parent() {}
pub(in crate::module) fn restricted() {}
"####,
    ) else {
        return;
    };
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_fenced_or_unattached_headings_when_checked_then_docs_still_fail() {
    if !tool_present("python3", "--version") {
        return;
    }
    for docs in [
        "/// ```text\n/// # Usage\n/// # Examples\n/// # See also\n/// ```\n",
        "/// # Usage\n/// # Examples\n/// # See also\nfn private() {}\n",
        "//! # Usage\n//! # Examples\n//! # See also\n",
    ] {
        let Some(output) = check(&format!("{docs}pub fn missing() {{}}")) else {
            return;
        };
        assert_eq!(output.status.code(), Some(1));
        assert!(
            String::from_utf8(output.stdout)
                .unwrap()
                .contains("# Usage")
        );
    }
}

#[test]
fn given_crate_sources_when_cli_runs_then_all_public_functions_pass() {
    if !tool_present("python3", "--version") {
        return;
    }
    let Ok(output) = Command::new("python3")
        .args(["-I", "tools/lint/check_fn_docs.py"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        eprintln!("SKIP: python3 cannot start");
        return;
    };
    assert!(output.status.success(), "{output:?}");
}
#[test]
fn given_generated_and_handwritten_forms_when_checked_then_only_generated_docs_are_inherited() {
    if !tool_present("python3", "--version") {
        return;
    }
    let output = Command::new("python3")
        .args([
            "-I",
            "-c",
            r#"import pathlib, runpy, tempfile
checker = runpy.run_path('tools/lint/check_fn_docs.py')['main']
with tempfile.TemporaryDirectory() as folder:
    root = pathlib.Path(folder)
    generated = root / 'src/generated'
    generated.mkdir(parents=True)
    (generated / 'forms.rs').write_text('pub fn generated_ratio() {}')
    checker.__globals__['ROOT'] = root
    assert checker() == 0
    (root / 'src/plain.rs').write_text('pub fn handwritten_ratio() {}')
    assert checker() == 1
"#,
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    let diagnostics = String::from_utf8(output.stdout).unwrap();
    assert!(diagnostics.contains("handwritten_ratio: missing"));
    assert!(!diagnostics.contains("generated_ratio: missing"));
}
