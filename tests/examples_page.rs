//! Worked examples page: each Rust block matches its test here, and each printed result matches the code.

use ricemath_ht_hx::{
    Error, counterflow_effectiveness, counterflow_lmtd, counterflow_ntu, shell_tube_effectiveness,
};
use std::fs;
use std::path::PathBuf;

const PAGE: &str = "docs/pages/examples.md";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Read the page, or return None when the docs folder is not in this copy of the package.
fn page() -> Option<String> {
    if !root().join("docs").is_dir() {
        println!("examples page: docs/ is not in this folder; skipped");
        return None;
    }
    Some(fs::read_to_string(root().join(PAGE)).expect("docs/pages/examples.md is missing"))
}

fn unindent(line: &str) -> &str {
    line.strip_prefix("    ").unwrap_or(line)
}

/// The code between the braces of `fn main`, with the indent removed.
fn block_body(code: &str) -> String {
    let inner = code.split_once(" {\n").expect("block has a fn header").1;
    inner
        .strip_suffix("\n}")
        .expect("block ends with a brace")
        .lines()
        .map(unindent)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The code between the braces of the named test, with the indent removed.
fn test_body(source: &str, name: &str) -> String {
    let rest = source
        .split_once(name)
        .unwrap_or_else(|| panic!("{name} is missing"))
        .1;
    let inner = rest.split_once(" {\n").expect("test has a fn header").1;
    inner
        .split("\n}")
        .next()
        .expect("test ends with a brace")
        .lines()
        .map(unindent)
        .collect::<Vec<_>>()
        .join("\n")
}

fn rust_blocks(page: &str) -> Vec<&str> {
    page.split("```rust\n")
        .skip(1)
        .map(|rest| rest.split("\n```").next().unwrap())
        .collect()
}

/// The text block that follows the marker of the example.
fn expected_output(page: &str, example: usize) -> String {
    let marker = format!("<!-- expected output of example-{example} -->");
    assert_eq!(
        page.matches(&marker).count(),
        1,
        "one marker for example {example}"
    );
    let rest = page.split_once(&marker).unwrap().1;
    rest.split_once("```text\n")
        .expect("output block follows the marker")
        .1
        .split_once("```")
        .expect("output block ends")
        .0
        .to_string()
}

#[test]
fn examples_page_blocks_match_their_tests() {
    let Some(page) = page() else { return };
    let source = fs::read_to_string(root().join("tests/examples_page.rs")).unwrap();
    let blocks = rust_blocks(&page);
    assert_eq!(blocks.len(), 4, "the page has four Rust blocks");
    for (index, block) in blocks.iter().enumerate() {
        let name = format!("fn example_{}_block()", index + 1);
        assert_eq!(
            test_body(&source, &name),
            block_body(block),
            "example {} differs from its test",
            index + 1
        );
    }
}

#[test]
fn examples_page_printed_results_match_the_code() -> Result<(), Error> {
    let Some(page) = page() else { return Ok(()) };
    let printers: [fn() -> Result<String, Error>; 4] = [
        example_1_text,
        example_2_text,
        example_3_text,
        example_4_text,
    ];
    for (index, printer) in printers.iter().enumerate() {
        assert_eq!(
            printer()?,
            expected_output(&page, index + 1),
            "printed result of example {} differs",
            index + 1
        );
    }
    Ok(())
}

fn example_1_text() -> Result<String, Error> {
    let effectiveness = counterflow_effectiveness(2.0_f64, 0.5)?;
    Ok(format!("effectiveness: {effectiveness:.6}\n"))
}

fn example_2_text() -> Result<String, Error> {
    let ntu = counterflow_ntu(0.6_f64, 0.5)?;
    Ok(format!("NTU: {ntu:.6}\n"))
}

fn example_3_text() -> Result<String, Error> {
    let lmtd = counterflow_lmtd(100.0_f64, 80.0, 20.0, 40.0)?;
    Ok(format!("LMTD: {lmtd:.6} C\n"))
}

fn example_4_text() -> Result<String, Error> {
    let effectiveness = shell_tube_effectiveness(2.0_f64, 0.5, 2)?;
    Ok(format!("effectiveness: {effectiveness:.6}\n"))
}

#[test]
fn example_1_block() -> Result<(), Error> {
    use ricemath_ht_hx::counterflow_effectiveness;

    let ntu = 2.0_f64; // NTU, no unit.
    let cr = 0.5_f64; // Cmin / Cmax, no unit.
    let effectiveness = counterflow_effectiveness(ntu, cr)?;
    println!("effectiveness: {effectiveness:.6}");
    Ok(())
}

#[test]
fn example_2_block() -> Result<(), Error> {
    use ricemath_ht_hx::counterflow_ntu;

    let effectiveness = 0.6_f64; // Share of the highest possible heat transfer, no unit.
    let cr = 0.5_f64; // Cmin / Cmax, no unit.
    let ntu = counterflow_ntu(effectiveness, cr)?;
    println!("NTU: {ntu:.6}");
    Ok(())
}

#[test]
fn example_3_block() -> Result<(), Error> {
    use ricemath_ht_hx::counterflow_lmtd;

    // Temperatures in degrees C.
    let lmtd = counterflow_lmtd(100.0_f64, 80.0, 20.0, 40.0)?;
    println!("LMTD: {lmtd:.6} C");
    Ok(())
}

#[test]
fn example_4_block() -> Result<(), Error> {
    use ricemath_ht_hx::shell_tube_effectiveness;

    let ntu = 2.0_f64; // NTU, no unit.
    let cr = 0.5_f64; // Cmin / Cmax, no unit.
    let effectiveness = shell_tube_effectiveness(ntu, cr, 2)?;
    println!("effectiveness: {effectiveness:.6}");
    Ok(())
}
