//! Checks that README.md, the crates.io page, is written for users of the crate.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    let mut offset = 0;
    for line in README.lines() {
        if line == heading {
            return offset;
        }
        offset += line.len() + 1;
    }
    panic!("README.md has no heading {heading}");
}

#[test]
fn first_line_is_the_crate_name() {
    // Given README.md, when reading line 1, then it is the crate name only.
    assert_eq!(README.lines().next(), Some("# ricemath-ht-hx"));
}

#[test]
fn introduction_comes_before_install() {
    // Given README.md, when reading the first paragraph, then it describes the calculations.
    let intro = &README[..position("## Install")];
    assert!(intro.contains("heat exchanger"), "{intro}");
    assert!(intro.contains("effectiveness-NTU"), "{intro}");
}

#[test]
fn install_example_and_citations_are_in_order() {
    // Given README.md, when finding the main headings, then they are in reading order.
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    assert!(README.contains("cargo add ricemath-ht-hx"));
    assert!(README[install..example].contains("cargo add ricemath-ht-hx"));
    assert!(README[install..example].contains("ricemath-ht-hx = \"0.1\""));
}

#[test]
fn no_repository_work_text() {
    // Given README.md, when searching it, then no text about the work on the repository is found.
    for text in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}

#[test]
fn other_languages_follow_the_example() {
    // Given README.md, when it has other languages, then each has a header, a status and a link.
    if README.lines().any(|line| line == "## Other languages") {
        let start = position("## Other languages");
        assert!(position("## Example") < start);
        let end = position("## Citations and licence");
        let mut last = start;
        for (header, doc) in [
            ("### Python", "docs/python.md"),
            ("### C", "docs/c-api.md"),
            ("### WebAssembly and JavaScript", "docs/wasm.md"),
            ("### Go", "docs/go.md"),
            ("### Perl", "docs/perl.md"),
            ("### Excel (Office add-in)", "docs/excel.md"),
            ("### Excel (XLL add-in)", "docs/excel-xll.md"),
            ("### MATLAB and Octave", "docs/matlab.md"),
        ] {
            let at = position(header);
            assert!(at > last && at < end, "{header} is out of place");
            last = at;
            let body = README[at..].split("\n\n").nth(1).unwrap();
            assert!(body.contains(&format!("See [{doc}]({doc}).")), "{header}");
            assert!(
                body.contains("Status: complete, not yet published.")
                    || body.contains("Status: complete.")
                    || body.contains("Status: partial."),
                "{header}"
            );
        }
    }
}
