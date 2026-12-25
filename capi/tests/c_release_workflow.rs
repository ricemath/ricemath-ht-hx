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

fn matrix_entries(workflow: &str) -> Vec<(String, String)> {
    let build = workflow.split("\n  release:\n").next().unwrap_or_default();
    let mut entries = Vec::new();
    let mut target = String::new();
    for line in build.lines() {
        let line = line.trim().trim_start_matches("- ");
        if let Some(value) = line.strip_prefix("target: ") {
            target = value.to_string();
        } else if let Some(value) = line.strip_prefix("level: ") {
            entries.push((target.clone(), value.to_string()));
        }
    }
    entries
}

fn unique_targets(entries: &[(String, String)]) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    for (target, _) in entries {
        if !targets.contains(target) {
            targets.push(target.clone());
        }
    }
    targets
}

fn listed_targets(workflow: &str) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    for line in workflow.lines() {
        if let Some(value) = line.trim().strip_prefix("- target: ") {
            if !targets.iter().any(|t| t == value) {
                targets.push(value.to_string());
            }
        }
    }
    targets
}

// Given the C release matrix, when read, then it has the 10 archives and 6 targets.
#[test]
fn given_matrix_when_read_then_ten_entries_and_six_targets() {
    let workflow = read(".github/workflows/c-release.yml");
    let entries = matrix_entries(&workflow);
    assert_eq!(entries.len(), 10);
    let targets = unique_targets(&entries);
    assert_eq!(targets.len(), 6);
    assert!(targets.iter().any(|t| t == "aarch64-pc-windows-msvc"));
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["baseline", "x86-64-v3", "x86-64-v4"] {
            assert!(entries.contains(&(target.to_string(), level.to_string())));
        }
    }
    assert_eq!(entries.iter().filter(|e| e.1 == "baseline").count(), 6);
    assert!(workflow.contains("os: windows-11-arm"));
    for other in ["maven.yml", "nuget.yml"] {
        let text = read(&format!(".github/workflows/{other}"));
        assert_eq!(listed_targets(&text), targets, "{other}");
    }
}

// Given the level builds, when read, then each turns FMA off and none uses native.
#[test]
fn given_level_builds_when_read_then_fma_is_off_and_replay_runs() {
    let workflow = read(".github/workflows/c-release.yml");
    assert!(workflow.contains("RUSTFLAGS=-C target-cpu=${LEVEL} -C target-feature=-fma"));
    assert!(!workflow.contains("target-cpu=native"));
    assert!(workflow.contains("package=\"${package}-${LEVEL}\""));
    assert!(workflow.contains("name: c-archive-${{ matrix.target }}-${{ matrix.level }}"));
    assert!(workflow.contains("-arch=$arch -host_arch=$arch"));
    assert!(workflow.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(workflow.contains("python/tests/test_replay.py"));
    assert!(workflow.contains("hx._backend is None"));
    assert!(workflow.contains("built and not run"));
    assert!(workflow.contains("test \"${#archives[@]}\" -eq 10"));
    assert!(!workflow.contains("-eq 5"));
    // Replay results come from the baseline build and the check runs before packing.
    let replay = workflow.find("test_replay.py").unwrap_or(usize::MAX);
    let pack = workflow.find("Pack with stable entry order").unwrap_or(0);
    assert!(
        replay < pack,
        "replay must run before the archive is packed"
    );
}

// Given the C docs, when read, then the archive table lists the normal archive first.
#[test]
fn given_c_docs_when_read_then_level_archives_are_documented() {
    let docs = read("docs/c-api.md");
    let table = docs
        .split("## Prebuilt archives")
        .nth(1)
        .unwrap_or_default();
    let normal = table.find("| Normal").expect("normal row");
    for level in ["x86-64-v3", "x86-64-v4"] {
        let at = table.find(&format!("-{level}.")).expect(level);
        assert!(normal < at, "normal archive must come first");
    }
    assert!(table.contains("/lib64/ld-linux-x86-64.so.2 --help"));
    assert!(table.contains("aarch64-pc-windows-msvc"));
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
