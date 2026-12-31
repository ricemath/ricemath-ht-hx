//! The language lint entry point selects changes and reports failures without real linters.
#![cfg(unix)]
use core::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct Sandbox(PathBuf);

impl Drop for Sandbox {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("remove temporary repository");
    }
}

fn command(dir: &Path, program: &str, args: &[&str]) -> Output {
    Command::new(program)
        .args(args)
        .current_dir(dir)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .output()
        .expect("run command")
}

fn sandbox() -> Option<Sandbox> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("no tools/ folder here; language lint script tests skipped");
        return None;
    }
    let script = fs::read(root.join("tools/lint.sh")).expect("tools/lint.sh is missing");
    let dir = std::env::temp_dir().join(format!(
        "hx-lint-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    for folder in ["tools", "wasm", "cobol", "bin", "home"] {
        fs::create_dir_all(dir.join(folder)).expect("create sandbox folder");
    }
    fs::write(dir.join("tools/lint.sh"), script).expect("copy lint script");
    fs::write(dir.join("wasm/check.js"), "const value = 1;\n").expect("source");
    fs::write(
        dir.join("cobol/check.cob"),
        "       identification division.\n",
    )
    .expect("source");
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec!["commit", "-qm", "initial"],
        vec!["update-ref", "refs/remotes/origin/main", "HEAD"],
    ] {
        let out = command(&dir, "/usr/bin/git", &args);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    // Only shell utilities and the selected fake linter are visible to the script.
    for tool in [
        "dirname", "mktemp", "mkdir", "sleep", "git", "cut", "sort", "grep", "cat", "touch",
        "find", "python3", "tr",
    ] {
        std::os::unix::fs::symlink(format!("/usr/bin/{tool}"), dir.join("bin").join(tool))
            .expect("link shell utility");
    }
    Some(Sandbox(dir))
}

fn lint(repo: &Sandbox, args: &[&str], fail: bool) -> Output {
    Command::new("/bin/sh")
        .arg("tools/lint.sh")
        .args(args)
        .current_dir(&repo.0)
        .env("HOME", repo.0.join("home"))
        .env("PATH", repo.0.join("bin"))
        .env("RICEMATH_JS_TOOLS", repo.0.join("js-tools"))
        .env("FAKE_FAIL", if fail { "1" } else { "0" })
        .output()
        .expect("run lint script")
}

fn fake_node(repo: &Sandbox) {
    use std::os::unix::fs::PermissionsExt;
    let path = repo.0.join("bin/node");
    fs::write(&path, "#!/bin/sh\necho fake-node\nexit \"$FAKE_FAIL\"\n").unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
}

#[test]
fn clean_branch_names_no_language() {
    let Some(repo) = sandbox() else { return };
    let out = lint(&repo, &[], false);
    assert!(out.status.success(), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(repo) = sandbox() else { return };
    fake_node(&repo);
    fs::write(repo.0.join("wasm/new.js"), "const added = 1;\n").unwrap();
    let out = lint(&repo, &[], false);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "lint: wasm is done\n");
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some(repo) = sandbox() else { return };
    fake_node(&repo);
    let out = lint(&repo, &["wasm"], true);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("fake-node"), "{text}");
    assert!(text.contains("lint: wasm has findings"), "{text}");
}

#[test]
fn missing_tool_fails() {
    let Some(repo) = sandbox() else { return };
    let out = lint(&repo, &["wasm"], false);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("lint: wasm has findings"));
}

#[test]
fn configured_js_tools_take_precedence_over_path() {
    use std::os::unix::fs::PermissionsExt;
    let Some(repo) = sandbox() else { return };
    fake_node(&repo);
    let bin = repo.0.join("js-tools/node_modules/.bin");
    fs::create_dir_all(&bin).unwrap();
    let node = bin.join("node");
    fs::write(&node, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(node, fs::Permissions::from_mode(0o755)).unwrap();
    let out = lint(&repo, &["wasm"], true);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "lint: wasm is done\n");
}

#[test]
fn committed_change_selects_only_its_language() {
    let Some(repo) = sandbox() else { return };
    fake_node(&repo);
    fs::write(repo.0.join("wasm/check.js"), "const changed = 2;\n").unwrap();
    for args in [
        ["add", "wasm/check.js"].as_slice(),
        &["commit", "-qm", "change"],
    ] {
        assert!(command(&repo.0, "/usr/bin/git", args).status.success());
    }
    let out = lint(&repo, &[], false);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "lint: wasm is done\n");
}

#[test]
fn list_names_present_languages_without_running_tools() {
    let Some(repo) = sandbox() else { return };
    let out = lint(&repo, &["--list"], false);
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "wasm\ncobol\n");
}

#[test]
fn gate_retains_excel_eslint_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("no tools/ folder here; Excel ESLint gate check skipped");
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("tools/gate.sh is missing");
    assert!(
        gate.lines().any(|line| {
            line.trim()
                == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"
        }),
        "the gate must retain the Excel ESLint command with its configuration and strict warning limit"
    );
}
