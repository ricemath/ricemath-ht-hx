//! Gate test: every `LIB_` variable that a container script in the release
//! workflow uses must be passed into the container with `-e`. `docker run`
//! gives the container only the variables named by `-e`, so a missing one
//! reads as "parameter not set" inside the container.

use std::collections::BTreeSet;

const WORKFLOW: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/.github/workflows/release-ci.yml"
);

/// Names of the `LIB_` variables that appear as `$LIB_X` or `${LIB_X}` in `text`.
fn lib_vars_in(text: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'$' {
            let mut j = i + 1;
            if j < bytes.len() && bytes[j] == b'{' {
                j += 1;
            }
            if text[j..].starts_with("LIB_") {
                let start = j;
                while j < bytes.len()
                    && (bytes[j].is_ascii_uppercase()
                        || bytes[j].is_ascii_digit()
                        || bytes[j] == b'_')
                {
                    j += 1;
                }
                found.insert(text[start..j].to_string());
            }
            i = j;
        } else {
            i += 1;
        }
    }
    found
}

/// Names given with `-e` in the `docker run` header lines of one block.
fn passed_vars(header: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut words = header.split_whitespace().peekable();
    while let Some(w) = words.next() {
        if w == "-e" {
            if let Some(name) = words.peek() {
                names.insert(name.trim_end_matches('\\').to_string());
            }
        } else if let Some(name) = w.strip_prefix("-e") {
            if !name.is_empty() {
                names.insert(name.trim_end_matches('\\').to_string());
            }
        }
    }
    names
}

#[test]
fn every_lib_variable_used_in_an_alpine_container_is_passed_with_e() {
    let text = std::fs::read_to_string(WORKFLOW).expect("read release-ci.yml");
    let lines: Vec<&str> = text.lines().collect();

    let mut blocks_checked = 0;
    let mut idx = 0;
    while idx < lines.len() {
        if !lines[idx].contains("docker run") {
            idx += 1;
            continue;
        }
        // The header runs to the line that opens the container script (`sh -eu -c '`).
        let start = idx;
        let mut sh_line = idx;
        while sh_line < lines.len() && !lines[sh_line].contains("sh -eu -c '") {
            sh_line += 1;
            if sh_line < lines.len() && lines[sh_line].contains("docker run") {
                break;
            }
        }
        if sh_line >= lines.len() || lines[sh_line].contains("docker run") {
            // A docker run without a container script (for example binfmt): skip it.
            idx = sh_line.max(idx + 1);
            continue;
        }
        // The script ends at the line whose trimmed text is a lone `'`.
        let mut end = sh_line + 1;
        while end < lines.len() && lines[end].trim() != "'" {
            end += 1;
        }
        let header = lines[start..=sh_line].join("\n");
        let script = lines[sh_line + 1..end].join("\n");

        let given = passed_vars(&header);
        let used = lib_vars_in(&script);
        assert!(
            !used.is_empty(),
            "docker block at line {} uses no LIB_ variable",
            start + 1
        );
        let missing: Vec<&String> = used.iter().filter(|v| !given.contains(*v)).collect();
        assert!(
            missing.is_empty(),
            "docker block at line {}: script uses {:?} but -e does not pass them",
            start + 1,
            missing
        );
        blocks_checked += 1;
        idx = end + 1;
    }

    assert!(
        blocks_checked >= 1,
        "expected the Alpine container block, found {blocks_checked}"
    );
}

#[test]
fn lib_crate_is_passed_into_the_alpine_container() {
    let text = std::fs::read_to_string(WORKFLOW).expect("read release-ci.yml");
    let header_has_crate = text
        .lines()
        .skip_while(|l| !l.contains("docker run --rm -v"))
        .take(3)
        .any(|l| {
            l.split_whitespace()
                .any(|w| w == "-e" || w == "-eLIB_CRATE")
                && l.contains("LIB_CRATE")
        });
    assert!(
        header_has_crate,
        "-e LIB_CRATE is missing from the Alpine docker run"
    );
}

#[test]
fn lib_vars_finds_plain_and_braced_forms() {
    let found = lib_vars_in("cargo test -p \"$LIB_CAPI_PACKAGE\" x ${LIB_CRATE}-* $HOME");
    let expected: BTreeSet<String> = ["LIB_CAPI_PACKAGE", "LIB_CRATE"]
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(found, expected);
}
