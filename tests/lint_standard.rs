//! Repository lint policy regression tests.
use std::process::Command;

/// Given the lint standard, when checked and mutation-tested, then it passes.
#[test]
fn lint_standard_and_rejected_mutations() {
    let result = Command::new("python3")
        .args(["-I", "tools/lint/check_lints.py", "--self-test"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3 must run the lint policy self-test");
    assert!(result.success());
}

/// Given a source-only refresh, fixture bytes stay unchanged and tampering is rejected.
#[test]
fn source_hash_refresh_preserves_and_checks_fixtures() {
    let script = r##"
from pathlib import Path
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
    before = {path: path.read_bytes() for path in fixtures}
    generator = root / "tools/oracle/gen_fixtures.py"
    generator.write_bytes(generator.read_bytes() + b"\n# lint-only edit\n")
    command = [sys.executable, "-I", str(generator), "--refresh-source-hashes"]
    result = subprocess.run(command, check=False, capture_output=True)
    assert result.returncode == 0, result.stderr
    assert all(path.read_bytes() == data for path, data in before.items())
    manifest = root / "tests/fixtures/MANIFEST"
    content = manifest.read_bytes()
    assert content != (original / "tests/fixtures/MANIFEST").read_bytes()
    fixtures[0].write_bytes(before[fixtures[0]] + b"# mutation\n")
    result = subprocess.run(command, check=False, capture_output=True)
    assert result.returncode != 0
    assert b"fixture changed" in result.stderr
    assert manifest.read_bytes() == content
"##;
    let result = Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("python3 must run the generator integrity test");
    assert!(result.success());
}
