//! Repository hygiene: git tracks no compiler output, built library, scratch file or run log,
//! and no tracked file holds a real user's home-directory path.
//!
//! Given the index, when `git ls-files` is read, then no path is that kind of output
//! (`given_the_index_when_listed_then_no_generated_output`).
//! Given each tracked file, when its bytes are read, then none hold a user home path
//! (`given_tracked_files_when_read_then_no_user_home_path`).
//! Given the ignore rules, when a new build product is created, then `git status` stays quiet
//! (`given_ignore_rules_when_a_new_build_product_is_added_then_status_stays_clean`).

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// True when git starts. Otherwise print a SKIP reason, so the caller can return.
fn git_available() -> bool {
    let ok = Command::new("git").arg("--version").output().is_ok();
    if !ok {
        eprintln!("SKIP: git cannot start");
    }
    ok
}

fn git(args: &[&str]) -> Output {
    Command::new("git")
        .args(args)
        .current_dir(repo())
        .output()
        .unwrap_or_else(|_| panic!("git must run ({args:?})"))
}

fn tracked_paths() -> Vec<String> {
    let output = git(&["ls-files", "-z"]);
    assert!(output.status.success(), "git ls-files failed");
    output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf8(path.to_vec()).expect("tracked paths are utf-8"))
        .collect()
}

fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

const GENERATED_ENDS: &[&str] = &[
    ".o",
    ".obj",
    ".ali",
    ".a",
    ".so",
    ".dylib",
    ".dll",
    ".bexch",
    ".adb.stderr",
    ".adb.stdout",
    ".ads.stderr",
    ".ads.stdout",
];

fn is_generated(path: &str) -> bool {
    let name = file_name(path);
    if name == "octave-workspace" || name == "octave-workspace~" {
        return true;
    }
    let in_ada_object_tree =
        path.split('/').next() == Some("ada") && path.split('/').any(|part| part == "obj");
    if in_ada_object_tree {
        return true;
    }
    GENERATED_ENDS.iter().any(|end| name.ends_with(end))
}

fn contains_user_home(bytes: &[u8]) -> bool {
    // Split so this source is a pattern, not a home path of a real user.
    let marks = [
        concat!("/ho", "me/").as_bytes(),
        concat!("/Us", "ers/").as_bytes(),
    ];
    for mark in marks {
        let mut start = 0;
        while let Some(found) = find_at(bytes, mark, start) {
            let after = found + mark.len();
            if user_then_slash(bytes, after) {
                return true;
            }
            start = after;
        }
    }
    false
}

fn find_at(haystack: &[u8], needle: &[u8], start: usize) -> Option<usize> {
    haystack
        .get(start..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|index| index + start)
}

fn user_then_slash(bytes: &[u8], start: usize) -> bool {
    let mut index = start;
    let mut length = 0;
    while let Some(byte) = bytes.get(index) {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-') {
            length += 1;
            index += 1;
            continue;
        }
        return length > 0 && matches!(byte, b'/' | b'\\');
    }
    false
}

#[test]
fn given_the_index_when_listed_then_no_generated_output() {
    if !git_available() {
        return;
    }
    let generated: Vec<_> = tracked_paths()
        .into_iter()
        .filter(|path| is_generated(path))
        .collect();
    assert!(
        generated.is_empty(),
        "git tracks generated output: {generated:?}"
    );
}

#[test]
fn given_tracked_files_when_read_then_no_user_home_path() {
    if !git_available() {
        return;
    }
    let mut hits = Vec::new();
    for path in tracked_paths() {
        let absolute = repo().join(&path);
        if !absolute.is_file() {
            continue;
        }
        let bytes = fs::read(&absolute).unwrap_or_else(|_| panic!("read {path}"));
        if contains_user_home(&bytes) {
            hits.push(path);
        }
    }
    assert!(
        hits.is_empty(),
        "tracked files hold a user home path: {hits:?}"
    );
}

#[test]
fn given_ignore_rules_when_a_new_build_product_is_added_then_status_stays_clean() {
    if !git_available() {
        return;
    }
    let probes = [
        "ada/obj/lib/fresh.o",
        "ada/examples/obj/example/fresh.ali",
        "ada/tests/obj/bin/fresh-runner",
        "ada/tests/obj/tests/fresh.adb.stderr",
        "octave-workspace",
        "fortran/libfresh.a",
        "r/src/libfresh.so",
    ];
    let mut created = ProbeGuard::default();
    for relative in probes {
        let ignored = git(&["check-ignore", "--no-index", "-q", "--", relative]);
        assert!(
            ignored.status.success(),
            "{relative} is not ignored by .gitignore"
        );
        // A path still in the index is a deletion in progress. Do not write it back.
        let listed = git(&["ls-files", "--", relative]);
        assert!(
            listed.status.success(),
            "git ls-files failed for {relative}"
        );
        if !listed.stdout.is_empty() {
            continue;
        }
        let path = repo().join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap_or_else(|_| panic!("mkdir {}", parent.display()));
        }
        fs::write(&path, b"probe\n").unwrap_or_else(|_| panic!("write {relative}"));
        created.paths.push(path);
        let status = git(&[
            "status",
            "--porcelain",
            "--untracked-files=all",
            "--",
            relative,
        ]);
        assert!(status.status.success(), "git status failed for {relative}");
        assert!(
            status.stdout.is_empty(),
            "{relative} shows in git status: {}",
            String::from_utf8_lossy(&status.stdout)
        );
    }
}

#[derive(Default)]
struct ProbeGuard {
    paths: Vec<PathBuf>,
}

impl Drop for ProbeGuard {
    fn drop(&mut self) {
        for path in self.paths.drain(..) {
            remove_probe(&path);
        }
    }
}

fn remove_probe(path: &Path) {
    let _ = fs::remove_file(path);
    let mut parent = path.parent().map(Path::to_path_buf);
    let root = repo().to_path_buf();
    while let Some(dir) = parent {
        if dir == root || !dir.starts_with(&root) {
            break;
        }
        if fs::remove_dir(&dir).is_err() {
            break;
        }
        parent = dir.parent().map(PathBuf::from);
    }
}
