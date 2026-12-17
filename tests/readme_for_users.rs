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
fn sections_are_in_reading_order() {
    // Given README.md, when finding the main headings, then they are in reading order.
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let at = position(heading);
        assert!(at > last, "{heading} is out of order");
        last = at;
    }
    let install = &README[position("## Install")..position("## Quick start")];
    assert!(install.contains("cargo add ricemath-ht-hx"));
    assert!(install.contains("ricemath-ht-hx = \"0.1\""));
    assert!(install.contains("use ricemath_ht_hx::"));
}

#[test]
fn start_has_languages_and_plain_description_before_install() {
    // Given README.md, when reading its start, then Languages and the description come first.
    let start = &README[..position("## Install")];
    let languages = start.find("**Languages:**").expect("Languages line");
    let plain = start
        .find("This library helps you calculate")
        .expect("description");
    assert!(languages < plain);
    assert_eq!(
        README
            .lines()
            .nth(2)
            .map(|l| l.starts_with("**Languages:**")),
        Some(true)
    );
}

#[test]
fn release_notes_footer_and_no_progress_text() {
    // Given README.md, when searching it, then it has dated release notes and the footer.
    let notes = &README[position("## Release notes")..position("## Help")];
    assert!(notes.contains("### Rust 0.1.2 — 2026-12-14"));
    assert!(notes.contains("### Rust 0.1.1 — 2026-12-08"));
    assert!(notes.contains("### Rust 0.1.0 — 2026-12-08"));
    assert!(notes.find("0.1.2").unwrap() < notes.find("0.1.1").unwrap());
    assert!(notes.find("0.1.1").unwrap() < notes.find("0.1.0").unwrap());
    assert!(README.contains("[justanyone.com](https://justanyone.com)"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice."));
    assert!(README.contains("[MIT licence]"));
    assert!(README.contains("[Apache Licence 2.0]"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("## Other languages"));
    assert!(!README.contains("not yet published"));
    assert!(!README.contains("Status:"));
}

#[test]
fn every_function_section_has_the_same_parts() {
    // Given each function section, when reading it, then all seven parts are in order.
    let mut count = 0;
    for section in README.split("\n### `").skip(1) {
        let section = section.split("\n## ").next().unwrap();
        let name = section.split('`').next().unwrap();
        let mut last = 0;
        for label in [
            "**In plain words:**",
            "**Call:**",
            "**Inputs:**",
            "**Result:**",
            "**Errors:**",
            "**Example:**",
            "**Method:**",
        ] {
            let at = section
                .find(label)
                .unwrap_or_else(|| panic!("{name}: no {label}"));
            assert!(at > last, "{name}: {label} is out of order");
            last = at;
        }
        count += 1;
    }
    // The public API has 38 free functions and 12 Float methods.
    assert_eq!(count, 50, "function section count");
}

#[test]
fn links_are_absolute_or_inside_the_page() {
    // Given README.md, when reading each link, then it is an https link or a # link.
    for link in README.split("](").skip(1) {
        let target = link.split(')').next().unwrap();
        assert!(
            target.starts_with("https://") || target.starts_with('#'),
            "relative link {target}"
        );
    }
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
        "not yet published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(text), "README.md contains {text:?}");
    }
}
