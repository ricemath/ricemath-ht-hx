//! Repository lint policy regression tests.
mod tool_present;
use std::process::Command;
use tool_present::tool_present;

/// Given the lint standard, when checked and mutation-tested, then it passes.
#[test]
fn lint_standard_and_rejected_mutations() {
    if !tool_present("python3", "--version") {
        return;
    }
    let Ok(result) = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
    else {
        eprintln!("SKIP: python3 cannot start");
        return;
    };
    assert!(result.success());
}

/// Given a source-only refresh, fixture bytes stay unchanged and tampering is rejected.
#[test]
fn source_hash_refresh_preserves_and_checks_fixtures() {
    check_source_hash_refresh(false);
}

/// Given replacement fixtures, source refresh still checks the temporary fixture snapshot.
#[test]
fn source_hash_refresh_with_replacement_fixtures() {
    check_source_hash_refresh(true);
}

/// Python program of the source-refresh check; it runs in a temporary copy of the repository.
const SCRIPT: &str = r##"
from pathlib import Path
import hashlib
import shutil
import subprocess
import sys
import tempfile

original = Path.cwd()
with tempfile.TemporaryDirectory(prefix="lint-generator-") as directory:
    root = Path(directory)
    for name in ("tools/oracle", "tests/fixtures"):
        shutil.copytree(original / name, root / name)
    fixtures = sorted((root / "tests/fixtures").glob("*.tsv"))
    if sys.argv[1] == "true":
        # Repeat an existing generated row to model a larger fixture overlay.
        fixture = fixtures[0]
        rows = fixture.read_bytes().splitlines(keepends=True)
        fixture.write_bytes(fixture.read_bytes() + rows[-1])
    before = {path: path.read_bytes() for path in fixtures}
    # Dense runs replace TSVs without rewriting the repository manifest. Establish
    # the isolated snapshot's baseline before testing source refresh or tampering.
    manifest = root / "tests/fixtures/MANIFEST"
    baseline = []
    for line in manifest.read_text(encoding="utf-8").splitlines():
        if line.strip() and not line.startswith("#"):
            digest, count, name = line.split()
            path = root / name
            if path in before:
                data = before[path]
                digest = hashlib.sha256(data).hexdigest()
                count = sum(not row.startswith(b"#") for row in data.splitlines()) - 1
                line = f"{digest}  {count}  {name}"
        baseline.append(line)
    manifest.write_text("\n".join(baseline) + "\n", encoding="utf-8")
    baseline_content = manifest.read_bytes()
    generator = root / "tools/oracle/gen_fixtures.py"
    generator.write_bytes(generator.read_bytes() + b"\n# lint-only edit\n")
    command = [sys.executable, "-I", str(generator), "--refresh-source-hashes"]
    result = subprocess.run(command, check=False, capture_output=True)
    assert result.returncode == 0, result.stderr
    assert all(path.read_bytes() == data for path, data in before.items())
    content = manifest.read_bytes()
    assert content != baseline_content
    # A matching digest alone is insufficient: a stale row count must also fail.
    lines = content.decode("utf-8").splitlines()
    for index, line in enumerate(lines):
        if line.strip() and not line.startswith("#"):
            digest, count, name = line.split()
            if name == str(fixtures[0].relative_to(root)):
                lines[index] = f"{digest}  {int(count) + 1}  {name}"
    stale_count = ("\n".join(lines) + "\n").encode("utf-8")
    manifest.write_bytes(stale_count)
    result = subprocess.run(command, check=False, capture_output=True)
    assert result.returncode != 0, "source refresh accepted a stale fixture row count"
    assert b"fixture row count changed" in result.stderr
    assert manifest.read_bytes() == stale_count
    assert all(path.read_bytes() == data for path, data in before.items())
    manifest.write_bytes(content)
    fixtures[0].write_bytes(before[fixtures[0]] + b"# mutation\n")
    result = subprocess.run(command, check=False, capture_output=True)
    assert result.returncode != 0
    assert b"fixture changed" in result.stderr
    assert manifest.read_bytes() == content
"##;

fn check_source_hash_refresh(replace_fixture: bool) {
    if !tool_present("python3", "--version") {
        return;
    }
    let Ok(result) = Command::new("python3")
        .args(["-I", "-c", SCRIPT])
        .arg(replace_fixture.to_string())
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        eprintln!("SKIP: python3 cannot start");
        return;
    };
    assert!(
        result.status.success(),
        "fixture refresh check failed:\n{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
}
