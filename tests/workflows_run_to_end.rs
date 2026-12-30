//! Release workflows run to their end.
//!
//! Given the workflow files, when they are read, then each program they call is installed,
//! each `$LIB_` name is defined, and the CPAN tag check passes for matching tags only.
//! The unpacked crate has no `.github/` folder: then the tests print a message and pass.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn workflows() -> Option<PathBuf> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if dir.is_dir() {
        Some(dir)
    } else {
        eprintln!("no .github/workflows folder here; skipped");
        None
    }
}

fn read(name: &str) -> Option<String> {
    let dir = workflows()?;
    let path = dir.join(name);
    Some(
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display())),
    )
}

/// Split a workflow into jobs: (job name, text). Jobs are the two-space keys under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_key = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim().starts_with('#');
        if is_key {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn all_files() -> Vec<(String, String)> {
    let Some(dir) = workflows() else {
        return Vec::new();
    };
    let mut v = Vec::new();
    for e in fs::read_dir(dir).expect("workflows folder") {
        let p = e.expect("entry").path();
        if p.extension().is_some_and(|x| x == "yml") {
            let name = p.file_name().unwrap().to_string_lossy().to_string();
            v.push((name, fs::read_to_string(&p).expect("read workflow")));
        }
    }
    v
}

fn uses_word(job: &str, word: &str) -> bool {
    job.lines().any(|l| {
        let t = l
            .trim_start()
            .trim_start_matches("- ")
            .trim_start_matches("run: ");
        !t.starts_with('#') && !t.starts_with("name:") && t.split_whitespace().next() == Some(word)
            || (!l.trim_start().starts_with('#')
                && l.contains(&format!(" {word} "))
                && l.contains("-m ")
                && word == "pytest")
    })
}

/// Pure check: undefined `$LIB_` names in one workflow text.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut names = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 < bytes.len() {
        if bytes[i..].iter().take(4).collect::<String>() == "LIB_"
            && (i == 0 || !bytes[i - 1].is_alphanumeric() && bytes[i - 1] != '_')
        {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j] == '_' || bytes[j].is_ascii_digit())
            {
                j += 1;
            }
            let n: String = bytes[i..j].iter().collect();
            if !names.contains(&n) {
                names.push(n);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    names
        .into_iter()
        .filter(|n| {
            !text
                .lines()
                .any(|l| l.trim_start().starts_with(&format!("{n}:")))
        })
        .collect()
}

#[test]
fn every_lib_name_is_defined() {
    for (name, text) in all_files() {
        let missing = undefined_lib_names(&text);
        assert!(missing.is_empty(), "{name}: undefined names {missing:?}");
    }
}

#[test]
fn undefined_lib_name_is_found_and_named() {
    let bad = "env:\n  LIB_A: 1\njobs:\n  x:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(bad), vec!["LIB_B".to_string()]);
}

#[test]
fn cpanm_is_installed_with_perl5lib_before_use() {
    let Some(text) = read("cpan.yml") else { return };
    for (job, body) in jobs(&text) {
        let Some(first_use) = body.find("cpanm --notest") else {
            continue;
        };
        let before = &body[..first_use];
        assert!(
            before.contains("apt-get install -y cpanminus"),
            "{job}: cpanm not installed first"
        );
        assert!(
            before.contains("PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
            "{job}: PERL5LIB missing"
        );
    }
}

#[test]
fn pytest_is_installed_before_use() {
    for (name, text) in all_files() {
        for (job, body) in jobs(&text) {
            if let Some(use_at) = body.find("-m pytest") {
                assert!(
                    body[..use_at].contains("pip install") && body[..use_at].contains("pytest"),
                    "{name} {job}: pytest not installed first"
                );
            }
        }
    }
}

#[test]
fn java_jobs_have_setup_java() {
    for (name, text) in all_files() {
        for (job, body) in jobs(&text) {
            let uses = ["javac", "java", "mvn"].iter().any(|w| uses_word(&body, w));
            if uses {
                assert!(
                    body.contains("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961"),
                    "{name} {job}: no setup-java step"
                );
                assert!(
                    !body.contains("JAVA_HOME_"),
                    "{name} {job}: searches for a JAVA_HOME name"
                );
            }
        }
    }
}

#[test]
fn cpu_level_folder_is_made_first() {
    let Some(text) = read("c-release.yml") else {
        return;
    };
    let rustc = text.find("-o target/cpu-level").expect("cpu-level command");
    let mk = text[..rustc]
        .rfind("mkdir -p target\n")
        .expect("mkdir before rustc");
    assert!(rustc - mk < 80, "mkdir is not directly before rustc");
}

#[test]
fn release_fetches_each_cargo_lock() {
    let Some(text) = read("release.yml") else {
        return;
    };
    assert!(text.contains("git ls-files -- 'Cargo.lock' '*/Cargo.lock'"));
    assert!(!text.contains("      - run: cargo fetch --locked\n"));
}

fn tag_step_script() -> Option<String> {
    let text = read("cpan.yml")?;
    let at = text.find("name: Verify the tag version").expect("step");
    let rest = &text[at..];
    let run = rest.find("        run: |\n").expect("run") + "        run: |\n".len();
    let mut script = String::new();
    for l in rest[run..].lines() {
        if !l.starts_with("          ") {
            break;
        }
        script.push_str(&l[10..]);
        script.push('\n');
    }
    Some(script)
}

fn run_tag_step(script: &str, tag: &str) -> bool {
    let dir = std::env::temp_dir().join(format!("hx-cpan-tag-{}-{}", std::process::id(), tag));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("dist")).unwrap();
    fs::write(dir.join("dist/Math-RiceMath-HtHx-v0.2.0.tar.gz"), "").unwrap();
    let env_file = dir.join("env");
    fs::write(&env_file, "").unwrap();
    let ok = Command::new("bash")
        .arg("-c")
        .arg(script)
        .current_dir(&dir)
        .env("TAG_REF", tag)
        .env("GITHUB_ENV", &env_file)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let _ = fs::remove_dir_all(&dir);
    ok
}

#[test]
fn cpan_tag_step_accepts_matching_tags_only() {
    let Some(script) = tag_step_script() else {
        return;
    };
    assert!(run_tag_step(&script, "v0.2.0"));
    assert!(run_tag_step(&script, "perl-v0.2.0"));
    assert!(!run_tag_step(&script, "v0.2.1"));
}
