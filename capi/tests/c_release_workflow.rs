//! Offline contract checks for the C archive release workflow.

use std::{fs, path::Path};

const RELEASE_GUARD: &str = "github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
        .unwrap_or_default()
}

fn workflow_errors(workflow: &str) -> Vec<&'static str> {
    let mut errors = Vec::new();
    let header = workflow.split("jobs:").next().unwrap_or_default();
    for trigger in [
        "  push:",
        "    tags: ['v*', 'c-v*']",
        "  workflow_dispatch:",
    ] {
        if !header.lines().any(|line| line == trigger) {
            errors.push("missing trigger");
        }
    }
    let mut actions = 0;
    for line in workflow.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(action) = line.strip_prefix("uses:") {
            actions += 1;
            let pin = action.split('@').nth(1).unwrap_or_default();
            let sha = pin.split_whitespace().next().unwrap_or_default();
            if sha.len() != 40 || !sha.bytes().all(|byte| byte.is_ascii_hexdigit()) {
                errors.push("action is not pinned");
            }
        }
    }
    if actions == 0 {
        errors.push("missing actions");
    }
    for target in [
        "x86_64-unknown-linux-gnu",
        "aarch64-unknown-linux-gnu",
        "x86_64-apple-darwin",
        "aarch64-apple-darwin",
        "x86_64-pc-windows-msvc",
    ] {
        if !workflow.contains(&format!("target: {target}")) {
            errors.push("missing target");
        }
    }
    let release = workflow.split("\n  release:\n").nth(1).unwrap_or_default();
    if !release
        .lines()
        .any(|line| line == format!("    if: {RELEASE_GUARD}"))
    {
        errors.push("release must require a tag push");
    }
    for required in [
        "    needs: build",
        "      contents: write",
        "sha256sum *.tar.gz *.zip > SHA256SUMS.txt",
        "sha256sum -c SHA256SUMS.txt",
        "gh release view",
        "gh release create",
        "gh release upload",
        "--clobber",
    ] {
        if !release.contains(required) {
            errors.push("missing release operation");
        }
    }
    let build = workflow.split("\n  release:\n").next().unwrap_or_default();
    for required in [
        "permissions:\n  contents: read",
        "fail-fast: false",
        "cargo build --offline --locked --release --target",
        "cp capi/include/\"$LIB_HEADER\"",
        "cp LICENSE-MIT LICENSE-APACHE NOTICE",
        "gzip.GzipFile",
        "zipfile.ZipFile",
        "if-no-files-found: error",
    ] {
        if !build.contains(required) {
            errors.push("missing build operation");
        }
    }
    if build.contains("gh release") || build.contains("contents: write") {
        errors.push("release operation outside release job");
    }
    errors
}

#[test]
fn given_workflow_when_checked_then_release_contract_holds() {
    assert_eq!(
        workflow_errors(&read(".github/workflows/c-release.yml")),
        Vec::<&str>::new()
    );
}

#[test]
fn given_manual_release_or_unpinned_action_when_checked_then_rejected() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow_errors(&workflow).is_empty(), "baseline must pass");
    for guard in [
        "github.event_name == 'workflow_dispatch'",
        "startsWith(github.ref, 'refs/tags/v')",
        "github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
    ] {
        let changed = workflow.replace(RELEASE_GUARD, guard);
        assert!(workflow_errors(&changed).contains(&"release must require a tag push"));
    }
    let changed = workflow.replace("3d3c42e5aac5ba805825da76410c181273ba90b1", "v7.0.1");
    assert!(workflow_errors(&changed).contains(&"action is not pinned"));
}

#[test]
fn given_c_docs_when_read_then_prebuilt_archives_are_documented() {
    let docs = read("docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-ht-hx/releases",
        "ricemath-ht-hx-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
    ] {
        assert!(docs.contains(required), "missing documentation: {required}");
    }
}
