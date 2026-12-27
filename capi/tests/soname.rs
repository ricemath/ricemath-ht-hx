//! Linux check: the built shared library has the SONAME lib<name>.so, and a program
//! linked with its full path records only the short name as NEEDED.
#![cfg(target_os = "linux")]

use std::{path::PathBuf, process::Command};

const SONAME: &str = "libricemath_ht_hx_capi.so";

type TestResult = Result<(), String>;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

// Finds target/<profile>/ from the test binary: the nearest ancestor named debug or release.
// (Under some layouts the binary sits in target/<profile>/build/<pkg>/<hash>/out/.)
fn profile_dir() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("test binary path: {e}"))?;
    exe.ancestors()
        .find(|dir| {
            matches!(
                dir.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .map(PathBuf::from)
        .ok_or_else(|| "target profile folder not found".to_string())
}

fn shared_library() -> Result<PathBuf, String> {
    // Always build first: an old file in target/ may be left from before the change.
    let status = Command::new(env!("CARGO"))
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-ht-hx-capi",
        ])
        .status()
        .map_err(|e| format!("cargo build runs: {e}"))?;
    if !status.success() {
        return Err("cargo build of the C library failed".to_string());
    }
    let path = profile_dir()?.join(SONAME);
    if !path.exists() {
        return Err(format!("missing {}", path.display()));
    }
    Ok(path)
}

fn readelf_dynamic(path: &PathBuf) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    if !out.status.success() {
        return Err("readelf failed".to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn soname_of(dynamic: &str) -> Option<String> {
    dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split("Library soname: [").nth(1))
        .and_then(|rest| rest.split(']').next())
        .map(str::to_string)
}

fn needed_of(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split("Shared library: [").nth(1))
        .filter_map(|rest| rest.split(']').next())
        .map(str::to_string)
        .collect()
}

// Given the Linux build, when its dynamic section is read, then the SONAME is lib<name>.so.
#[test]
fn given_linux_build_when_read_then_soname_is_short_name() -> TestResult {
    let library = shared_library()?;
    let dynamic = readelf_dynamic(&library)?;
    if soname_of(&dynamic).as_deref() != Some(SONAME) {
        return Err(format!("SONAME is not {SONAME}:\n{dynamic}"));
    }
    Ok(())
}

// Given a program linked with the full path of the library, when read, then NEEDED has only the short name.
#[test]
fn given_program_linked_by_full_path_when_read_then_needed_is_short_name() -> TestResult {
    let library = shared_library()?;
    let out_dir = profile_dir()?.join("soname-check");
    std::fs::create_dir_all(&out_dir).map_err(|e| format!("output folder: {e}"))?;
    let program = out_dir.join("link-by-path");
    let smoke = manifest().join("tests/smoke.c");
    let include = manifest().join("include");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(&include)
        .arg(&smoke)
        .arg(&library)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    if !status.success() {
        return Err("link by full path failed".to_string());
    }
    let dynamic = readelf_dynamic(&program)?;
    let needed = needed_of(&dynamic);
    if !needed.iter().any(|n| n == SONAME) {
        return Err(format!("{SONAME} not in NEEDED:\n{dynamic}"));
    }
    if needed.iter().any(|n| n.contains('/')) {
        return Err(format!("NEEDED has a path: {needed:?}"));
    }
    Ok(())
}
