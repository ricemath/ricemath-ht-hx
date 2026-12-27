#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cppcheck dotnet eslint g++ gcc go gofumpt goimports golangci-lint \
  java javac javadoc jar maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker \
  prettier prove python3 R Rscript ruff rustup staticcheck tsc; do
  require_tool "$tool"
done
for module in typescript typescript-eslint @types/node; do
  node -e 'require("node:module").createRequire(process.argv[1] + "/package.json").resolve(process.argv[2] + "/package.json")' \
    "$JS_TOOLS" "$module" >/dev/null 2>&1 || fail "required Node module $module is missing"
done
require_target aarch64-unknown-linux-gnu
require_target thumbv7em-none-eabihf
require_target wasm32-unknown-unknown
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is missing"
python3 -c 'import pytest' >/dev/null 2>&1 || fail "required Python module pytest is missing"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "third-party licence texts: NOTICE is current and the packages carry the licence files"
python3 -I tools/third_party_notices.py --check
python3 -I tools/check_notice_copies.py

step "workflow actions are pinned by full commit hash"
uses_line='^[[:space:]]*(-[[:space:]]*)?uses[[:space:]]*:'
pinned_action='^[[:space:]]*(-[[:space:]]*)?uses: [A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+(/[A-Za-z0-9_./-]+)?@[0-9a-fA-F]{40} # [^[:space:]].*$'
for workflow in .github/workflows/*.yml; do
  [ -f "$workflow" ] || continue
  line_number=0
  while IFS= read -r line || [ -n "$line" ]; do
    line_number=$((line_number + 1))
    if [[ $line =~ $uses_line && ! $line =~ $pinned_action ]]; then
      printf 'gate: ERROR: %s:%s: action must be pinned by full commit hash with a tag comment\n' "$workflow" "$line_number" >&2
      exit 1
    fi
  done < "$workflow"
done

step "shared number crate: the checked copy matches its SNAPSHOT"
python3 -I tools/check_core_snapshot.py
python3 -I tools/check_core_snapshot.py --self-test

step "workflow action pins: no known-bad publish pin, every sha is 40 hex characters"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: dry run on workflow_dispatch, publish only on an npm-v tag in environment npm, tag/version check, pins"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "wheels workflow: py-v* trigger, publish needs wheels, id-token only on publish, version check, pins; Python version is the crate version"
python3 -I tools/check_wheels_workflow.py
python3 -I tools/check_wheels_workflow.py --self-test

step "Java Maven metadata and release workflow"
node --test java/tests/packaging.test.mjs
python3 -I - <<'CHECK_POM'
import pathlib
import tomllib
import xml.etree.ElementTree as ET

pom = ET.parse('java/pom.xml').getroot()
ns = {'m': 'http://maven.apache.org/POM/4.0.0'}

def field(path):
    value = pom.findtext('/'.join('m:' + part for part in path.split('/')), namespaces=ns)
    if not value or not value.strip():
        raise SystemExit('gate: ERROR: missing Maven field ' + path)
    return value

assert field('modelVersion') == '4.0.0'
assert field('groupId') == 'com.ricemath'
assert field('artifactId') == 'ricemath-ht-hx'
assert field('version') == tomllib.loads(pathlib.Path('Cargo.toml').read_text())['package']['version']
assert field('url') == 'https://ricemath.com'
for name in ('name', 'description', 'developers/developer/name', 'developers/developer/id',
             'scm/connection', 'scm/developerConnection', 'scm/url'):
    field(name)
licenses = pom.findall('m:licenses/m:license', ns)
assert {entry.findtext('m:name', namespaces=ns) for entry in licenses} == {'MIT', 'Apache-2.0'}
assert all(entry.findtext('m:url', namespaces=ns) for entry in licenses)
assert not pom.findall('.//m:dependency', ns), 'Java jar must have no dependencies'
assert field('properties/maven.compiler.release') == '22'
plugins = {entry.findtext('m:artifactId', namespaces=ns): entry for entry in pom.findall('m:build/m:plugins/m:plugin', ns)}
for name, goal in (('maven-source-plugin', 'jar-no-fork'), ('maven-javadoc-plugin', 'jar')):
    assert goal in [item.text for item in plugins[name].findall('.//m:goal', ns)]
print('Maven metadata: valid; version matches Cargo.toml')
CHECK_POM

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'CHECK_RELEASE'
import json
import pathlib
import re


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: release files: {message}")


# Read the scalar fields of the repository's CFF form, without a YAML dependency.
def cff_scalar(value):
    value = value.strip()
    if value.startswith('"'):
        return json.loads(value)
    if value.startswith("'") and value.endswith("'"):
        return value[1:-1].replace("''", "'")
    return value


citation = pathlib.Path('CITATION.cff').read_text(encoding='utf-8')
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r'([a-z-]+):\s*(.*)', line)
    if match:
        key, value = match.groups()
        require(key not in fields, f"duplicate CFF field {key}")
        fields[key] = cff_scalar(value)
    owner = re.fullmatch(r'\s*(?:-\s*)?(orcid|doi|date-released):\s*(.*)', line)
    if owner:
        require(owner[2].strip() == '""', f"CFF {owner[1]} must be absent or empty")

require(fields.get('cff-version') == '1.2.0', 'CFF version must be 1.2.0')
require(bool(fields.get('title')), 'CFF title is required')
require(fields.get('license') == 'MIT OR Apache-2.0', 'CFF license must be MIT OR Apache-2.0')
metadata = json.loads(pathlib.Path('.zenodo.json').read_text(encoding='utf-8'))
require(metadata.get('title') == fields['title'], 'titles must match')
require(metadata.get('license') == 'MIT OR Apache-2.0', 'Zenodo license must be MIT OR Apache-2.0')
for key in ('doi', 'publication_date'):
    require(metadata.get(key) == '', f"Zenodo {key} must be empty")
creators = metadata.get('creators')
require(isinstance(creators, list) and bool(creators), 'Zenodo creators are required')
for creator in creators:
    require(isinstance(creator, dict) and creator.get('orcid') == '', 'creator orcid must be empty')
CHECK_RELEASE

step "crates.io package: file list and size"
python3 -I - <<'CHECK_PACKAGE'
import os
import subprocess
import tarfile
import tempfile

# Extra paths of the Cargo.toml include list that tests read (empty when there are none).
EXTRA = ()
TOP = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
}
FOLDERS = ("src/", "tests/", "examples/")
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5000000


def require(condition, message):
    if not condition:
        raise SystemExit(f"gate: ERROR: crates.io package: {message}")


result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
require(result.returncode == 0, f"cargo package --list failed: {result.stderr.strip()}")
paths = [line.strip() for line in result.stdout.splitlines() if line.strip()]
for path in paths:
    allowed = path in TOP or path.startswith(FOLDERS + EXTRA)
    require(allowed, f"path not allowed in the package: {path}")
for path in REQUIRED:
    require(path in paths, f"required file missing from the package: {path}")
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if os.path.isfile(path):
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
require(size <= LIMIT, f"archive is {size} bytes, limit {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
CHECK_PACKAGE

step "crates.io package: unpack it and run its tests as a user gets them"
python3 -I - <<'CHECK_UNPACKED'
import glob
import os
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

root = os.getcwd()
env_base = dict(os.environ)
tmp = tempfile.mkdtemp(prefix="hx-package-test-")
try:
    for old in glob.glob("target/package/ricemath-ht-hx-*.crate"):
        os.remove(old)
    made = subprocess.run(
        ["cargo", "package", "--no-verify", "--allow-dirty", "--offline"],
        capture_output=True, text=True, check=False,
    )
    crates = glob.glob("target/package/ricemath-ht-hx-*.crate")
    unpacked = os.path.join(tmp, "unpacked")
    os.makedirs(unpacked)
    patch = None
    if made.returncode == 0 and len(crates) == 1:
        with tarfile.open(crates[0]) as tar:
            tar.extractall(unpacked, filter="data")
        names = os.listdir(unpacked)
        assert len(names) == 1, names
        pkg = os.path.join(unpacked, names[0])
    else:
        # The shared number crate is not on the registry yet: cargo package cannot resolve it offline.
        # Build the same file set from the package list and point the dependency at the checked copy.
        print("gate: note: cargo package failed offline; using the package file list instead")
        listing = subprocess.run(
            ["cargo", "package", "--list", "--allow-dirty", "--offline"],
            capture_output=True, text=True, check=True,
        )
        pkg = os.path.join(unpacked, "ricemath-ht-hx-unlisted")
        for path in listing.stdout.split():
            if os.path.isfile(path):
                os.makedirs(os.path.join(pkg, os.path.dirname(path)), exist_ok=True)
                shutil.copy(path, os.path.join(pkg, path))
        manifest = open(os.path.join(pkg, "Cargo.toml")).read()
        manifest = manifest.replace('path = "vendor/generated/num-core"',
                                    'path = "%s/vendor/generated/num-core"' % root)
        manifest = re.sub(r"^members = .*$", "members = []", manifest, flags=re.M)
        manifest = re.sub(r"^exclude = .*$", "", manifest, flags=re.M)
        open(os.path.join(pkg, "Cargo.toml"), "w").write(manifest)
    # A thin PATH: the build tools, and stubs that end with 127 for the programs a user may not have.
    tools = os.path.join(tmp, "bin")
    os.makedirs(tools)
    home_bin = os.path.expanduser("~/.cargo/bin")
    for name in ("cargo", "rustc", "cc", "gcc", "ld", "as", "ar"):
        found = shutil.which(name, path=home_bin + os.pathsep + os.environ.get("PATH", ""))
        if found:
            os.symlink(found, os.path.join(tools, name))
    for name in ("python3", "node", "git"):
        stub = os.path.join(tools, name)
        with open(stub, "w") as handle:
            handle.write("#!/bin/sh\necho 'gate: %s is not available in the package test' >&2\nexit 127\n" % name)
        os.chmod(stub, 0o755)
    env = dict(env_base)
    env["PATH"] = tools
    env["CARGO_TARGET_DIR"] = os.path.join(root, "target", "package-test")
    env.setdefault("HOME", os.path.expanduser("~"))
    run = subprocess.run(
        ["cargo", "test", "--offline"], cwd=pkg, env=env,
        stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, check=False,
    )
    total = sum(int(n) for n in re.findall(r"^test result: ok\. (\d+) passed", run.stdout, flags=re.M))
    if run.returncode != 0:
        print(run.stdout)
        raise SystemExit("gate: ERROR: the tests of the unpacked package failed")
    print(f"unpacked package: {total} tests passed")
    if total == 0:
        raise SystemExit("gate: ERROR: the unpacked package ran 0 tests")
finally:
    shutil.rmtree(tmp, ignore_errors=True)
CHECK_UNPACKED

step "user pages: shared plain words, coverage and page structure"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "sources and methods of each public function (standard library)"
node --test tests/bibliography/bibliography.test.mjs
python3 -I tools/bibliography.py --check

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also and Result Errors rustdoc sections"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
# The old prefix is written in two parts so this file does not name it; matching is case-sensitive.
a='py''rm'
b='PY''RM'
if git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/'; then
  fail "old Python name prefix: rename to pyrmath"
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
export RICEMATH_REPO_TESTS=1
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "SIMD: AVX2 and forced scalar tests, lint and no_std fallback"
cargo clippy --offline --locked $J --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --features simd
RICEMATH_HX_FORCE_SCALAR=1 cargo test --offline --locked $J --features simd --test batch
cargo test --offline --locked $J --no-default-features --features simd --test batch

step "SIMD: ARM64 NEON lint and batch tests under QEMU"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --all-targets -- -D warnings
cargo clippy --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --all-targets -- -D warnings
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
RICEMATH_HX_FORCE_SCALAR=1 cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --features simd --test batch
cargo test --offline --locked $J --target aarch64-unknown-linux-gnu --no-default-features --features simd --test batch

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: header is generated"
python3 -I tools/gen_capi.py --check
step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-ht-hx-capi
mkdir -p target/capi
step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke
step "C library: optional uncertainty header, layout and inclusion tests"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain_layout.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/uncertain_layout
target/capi/uncertain_layout
for f in uncertain_coexist uncertain_coexist_rev; do
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/$f.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/$f
  target/capi/$f
done
c++ -std=c++11 -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests capi/tests/uncertain_coexist.cpp target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/uncertain_coexist_cpp
step "C library: C99 propagation tests (replay, links, limits, atomic errors, four threads)"
cc -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain_propagate.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/uncertain_propagate
target/capi/uncertain_propagate
step "C library: C99 measured-call tests (_u and _f32_u: replay, links, warnings, atomic errors, four threads)"
cc -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/uncertain_measured.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/uncertain_measured
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/measured.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/measured
target/capi/measured
target/capi/uncertain_measured
target/capi/uncertain_coexist_cpp
step "C library: no_std static library for thumbv7em-none-eabihf"
cargo rustc --offline --locked $J --release -p ricemath-ht-hx-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
test -s target/thumbv7em-none-eabihf/release/libricemath_ht_hx_capi.a

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_ht_hx_capi -lm -o target/capi/example-shared
awk '
  $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "Java: build with javac -Xlint:all -Werror, tests, javadoc -Xdoclint:all, example of java/README.md"
cargo build --offline --locked $J --release -p ricemath-ht-hx-capi
mkdir -p target/java
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/java/fixture_results.tsv
JAVA_CLASSES=$(mktemp -d "$PWD/target/java/classes.XXXXXX")
mkdir -p target/java/test-classes target/java/doc
javac -Xlint:all -Werror --release 22 -d "$JAVA_CLASSES" java/src/main/java/com/ricemath/hthx/*.java
javac -Xlint:all -Werror --release 22 -cp "$JAVA_CLASSES" -d target/java/test-classes \
  java/src/test/java/com/ricemath/hthx/*.java java/examples/Example.java
JAVA_RUN="java --enable-native-access=ALL-UNNAMED -Dricemath.ht-hx.lib=$PWD/target/release/libricemath_ht_hx_capi.so"
for test in ErrorTest ReplayTest CoverageTest UncertainTest MeasuredOverloadTest; do
  $JAVA_RUN -Dhx.results="$PWD/target/java/fixture_results.tsv" -Dhx.header="$PWD/capi/include/ricemath_hx.h" \
    -Dhx.readme="$PWD/java/README.md" -Dhx.reference="$PWD/tests/data/uncertain_reference.tsv" -cp "$JAVA_CLASSES:target/java/test-classes" "com.ricemath.hthx.$test"
done
$JAVA_RUN -cp "$JAVA_CLASSES:target/java/test-classes" Example > target/java/example.actual
awk '$0 == "```text" { block = 1; next } block && $0 == "```" { exit } block { print }' java/README.md > target/java/example.expected
diff -u target/java/example.expected target/java/example.actual
javadoc -Xdoclint:all -Werror -quiet --release 22 -d target/java/doc java/src/main/java/com/ricemath/hthx/*.java 2>&1 | tee target/java/javadoc.log
test ! -s target/java/javadoc.log

step "Java jar: bundled library replay with no property or library path; cleanup at exit"
case "$(uname -m)" in
  x86_64|amd64) JAVA_ARCH=x86_64 ;;
  aarch64|arm64) JAVA_ARCH=aarch64 ;;
  *) fail "unsupported Java gate architecture" ;;
esac
mkdir -p "target/java/resources/native/linux-$JAVA_ARCH" target/java/extraction
cp target/release/libricemath_ht_hx_capi.so "target/java/resources/native/linux-$JAVA_ARCH/"
mkdir -p target/java/resources/META-INF
cp LICENSE-MIT LICENSE-APACHE NOTICE target/java/resources/META-INF/
jar --create --file target/java/ricemath-ht-hx.jar -C "$JAVA_CLASSES" com -C target/java/resources .
for test in LoaderTest ErrorTest ReplayTest CoverageTest UncertainTest; do
  env -u RICEMATH_HT_HX_LIB -u JAVA_TOOL_OPTIONS -u JDK_JAVA_OPTIONS -u _JAVA_OPTIONS \
    -u LD_LIBRARY_PATH -u DYLD_LIBRARY_PATH \
    java --enable-native-access=ALL-UNNAMED -Djava.library.path= -Djava.io.tmpdir="$PWD/target/java/extraction" \
    -Dhx.results="$PWD/target/java/fixture_results.tsv" -Dhx.header="$PWD/capi/include/ricemath_hx.h" \
    -Dhx.readme="$PWD/java/README.md" -Dhx.reference="$PWD/tests/data/uncertain_reference.tsv" -cp target/java/ricemath-ht-hx.jar:target/java/test-classes "com.ricemath.hthx.$test"
done
python3 -I - <<'CHECK_EXTRACTION'
from pathlib import Path
from zipfile import ZipFile
with ZipFile('target/java/ricemath-ht-hx.jar') as archive:
    assert not any(name.endswith('Test.class') for name in archive.namelist()), 'test class leaked into jar'
    assert 'META-INF/LICENSE-MIT' in archive.namelist()
    assert 'META-INF/LICENSE-APACHE' in archive.namelist()
assert not list(Path('target/java/extraction').iterdir()), 'jar extraction was not removed at exit'
print('Jar extraction cleanup: passed')
CHECK_EXTRACTION

step "C#: build with warnings as errors (no package source), format check, tests"
mkdir -p target/csharp
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/csharp/fixture_results.tsv
printf '<?xml version="1.0" encoding="utf-8"?>\n<configuration><packageSources><clear /></packageSources></configuration>\n' > target/csharp/nuget.config
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/RiceMath.HtHx.Tests.csproj --configfile target/csharp/nuget.config
dotnet build csharp/tests/RiceMath.HtHx.Tests.csproj --no-restore -warnaserror -c Release
dotnet format csharp/tests/RiceMath.HtHx.Tests.csproj --verify-no-changes --no-restore
env RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" \
  RICEMATH_HT_HX_RESULTS="$PWD/target/csharp/fixture_results.tsv" \
  dotnet target/csharp/bin/RiceMath.HtHx.Tests/Release/net10.0/RiceMath.HtHx.Tests.dll

step "C#: pack the NuGet package for this platform and replay it from a local folder"
node --test csharp/tests/packaging.test.mjs
python3 -I - <<'CHECK_NUGET_VERSION'
import pathlib
import re
import tomllib
version = tomllib.loads(pathlib.Path('Cargo.toml').read_text())['package']['version']
project = pathlib.Path('csharp/src/RiceMath.HtHx.csproj').read_text()
found = re.search(r'<Version>([^<]+)</Version>', project)
assert found and found.group(1) == version, 'csproj version differs from Cargo.toml'
CHECK_NUGET_VERSION
NUGET_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
rm -rf target/csharp/native target/csharp/pkg target/csharp/pkg-cache
mkdir -p target/csharp/native/runtimes/linux-x64/native target/csharp/pkg target/csharp/pkg-cache
cp target/release/libricemath_ht_hx_capi.so target/csharp/native/runtimes/linux-x64/native/
dotnet pack csharp/src/RiceMath.HtHx.csproj -c Release -p:NativeDir="$PWD/target/csharp/native" -o target/csharp/pkg
python3 -I - "$NUGET_VERSION" <<'CHECK_NUGET_PACKAGE'
import sys
import zipfile
import xml.etree.ElementTree as ET
version = sys.argv[1]
with zipfile.ZipFile(f'target/csharp/pkg/RiceMath.HtHx.{version}.nupkg') as archive:
    names = archive.namelist()
    spec = ET.fromstring(archive.read('RiceMath.HtHx.nuspec'))
ns = {'n': spec.tag.split('}')[0][1:]}
meta = spec.find('n:metadata', ns)
assert meta.findtext('n:id', namespaces=ns) == 'RiceMath.HtHx'
assert meta.findtext('n:version', namespaces=ns) == version
assert meta.find('n:license', ns).text == 'MIT OR Apache-2.0'
assert meta.findtext('n:readme', namespaces=ns) == 'README.md'
assert meta.find('n:repository', ns).get('url')
assert meta.findtext('n:projectUrl', namespaces=ns).rstrip('/') == 'https://ricemath.com'
assert meta.find('n:dependencies', ns) is None or not list(meta.iter('{%s}dependency' % ns['n']))
assert 'runtimes/linux-x64/native/libricemath_ht_hx_capi.so' in names
assert 'README.md' in names
assert any(name.endswith('RiceMath.HtHx.xml') for name in names), 'XML documentation missing'
print('NuGet package metadata: passed')
CHECK_NUGET_PACKAGE
printf '<?xml version="1.0" encoding="utf-8"?>\n<configuration><packageSources><clear /><add key="local" value="%s" /></packageSources></configuration>\n' "$PWD/target/csharp/pkg" > target/csharp/nuget-package.config
dotnet restore csharp/tests/RiceMath.HtHx.Tests.csproj --configfile target/csharp/nuget-package.config --packages target/csharp/pkg-cache -p:HtHxPackageVersion="$NUGET_VERSION"
dotnet build csharp/tests/RiceMath.HtHx.Tests.csproj --no-restore -warnaserror -c Release -p:HtHxPackageVersion="$NUGET_VERSION"
env -u RICEMATH_HT_HX_LIB RICEMATH_HT_HX_RESULTS="$PWD/target/csharp/fixture_results.tsv" \
  dotnet target/csharp/bin/RiceMath.HtHx.Tests-package/Release/net10.0/RiceMath.HtHx.Tests.dll

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
export RICEMATH_REPO_TESTS=1

step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod || { echo 'Go module must use the standard library only'; exit 1; }
for copy in go/testdata/fixtures/*; do
  source="tests/fixtures/${copy##*/}"
  cmp -s "$source" "$copy" || fail "fixture copy differs: $source and $copy"
done
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)

step "Go: the module alone (a copy of go/ outside the repository)"
(
  tmp=$(mktemp -d)
  trap 'python3 -c "import shutil, sys; shutil.rmtree(sys.argv[1])" "$tmp"' EXIT
  git archive --format=tar --output="$tmp/go.tar" HEAD go
  tar -xf "$tmp/go.tar" -C "$tmp"
  cd "$tmp/go"
  unset RICEMATH_REPO_TESTS
  export CGO_ENABLED=0
  test "$(go list -m)" = ricemath.com/ht-hx
  go build ./...
  go vet ./...
  go test -count=1 ./...
  go mod tidy -diff
)

step "Ada: version of alire.toml equals Cargo.toml"
CARGO_VERSION=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
grep -qx "version = \"$CARGO_VERSION\"" ada/alire.toml || fail "ada/alire.toml version differs from Cargo.toml"

ADA_OBJ="$PWD/target/ada"
export RICEMATH_ADA_OBJ="$ADA_OBJ"
# The gnatcheck tool lives in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"
  export PATH
fi
# The installed AUnit project (/usr/share/gpr/aunit.gpr) needs no other path.
if [ -d /usr/share/gpr ]; then
  GPR_PROJECT_PATH="/usr/share/gpr${GPR_PROJECT_PATH:+:$GPR_PROJECT_PATH}"
  export GPR_PROJECT_PATH
fi
ADA_STATUS_BEFORE=$(git status --porcelain --untracked-files=all -- ada)

step "Ada: build with warnings as errors (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  gprbuild -q -P ada/ricemath_ht_hx.gpr
else
  echo "SKIPPED: gprbuild"
fi

step "Ada: gnatformat --check (ada/)"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_ht_hx.gpr
else
  echo "SKIPPED: gnatformat"
fi

step "Ada: gnatcheck (ada/)"
if command -v gnatcheck >/dev/null 2>&1; then
  GNATCHECK_OUT="$ADA_OBJ/lib/gnatcheck.out"
  rm -f "$GNATCHECK_OUT"
  if ! GC_LOG=$( (cd ada && gnatcheck -q -P ricemath_ht_hx.gpr -rules -from=gnatcheck.rules) 2>&1 ); then
    GC_FINDINGS=""
    if [ -f "$GNATCHECK_OUT" ]; then
      GC_FINDINGS=$(grep -E ':[0-9]+:[0-9]+:' "$GNATCHECK_OUT" || true)
    fi
    if [ -n "$GC_FINDINGS" ]; then
      echo "gnatcheck findings (file:line:column: rule), from $GNATCHECK_OUT:"
      printf '%s\n' "$GC_FINDINGS"
    else
      echo "gnatcheck failed and $GNATCHECK_OUT has no finding with a file, line and column."
      echo "looked for: $GNATCHECK_OUT"
      echo "output of gnatcheck:"
      printf '%s\n' "$GC_LOG"
    fi
    fail "gnatcheck found rule violations"
  fi
else
  echo "SKIPPED: gnatcheck"
fi

step "Ada: gnatprove level 2, silver, on the SPARK units (ada/)"
if command -v gnatprove >/dev/null 2>&1; then
  (cd ada && gnatprove -P ricemath_ht_hx.gpr --level=2 --mode=silver --report=fail -j2 --warnings=error)
else
  echo "SKIPPED: gnatprove"
fi

step "Ada: AUnit tests for Float and Long_Float (ada/)"
if command -v gprbuild >/dev/null 2>&1; then
  if ! gprls -P aunit >/dev/null 2>&1 && ! [ -f /usr/share/gpr/aunit.gpr ]; then
    fail "AUnit is missing: gprbuild is installed but the project aunit.gpr was not found"
  fi
  gprbuild -q -P ada/tests/ricemath_ht_hx_tests.gpr || fail "the AUnit tests did not build (AUnit)"
  (cd ada && "$ADA_OBJ/bin/test_runner")
else
  echo "SKIPPED: AUnit"
fi
[ "$(git status --porcelain --untracked-files=all -- ada)" = "$ADA_STATUS_BEFORE" ] || fail "the Ada steps left a change under ada/"

step "Ada: every C uncertainty form has an Ada form (tools/check_ada_uncertainty.py, no --half)"
python3 -I tools/check_ada_uncertainty.py || fail "a C uncertainty form has no Ada form (names above)"

step "Ada: the uncertainty example of docs/ada.md, output as in the document"
if command -v gprbuild >/dev/null 2>&1 && gprbuild -q -P ada/examples/hx_example.gpr; then
  "$ADA_OBJ/bin/hx_uncertain_example_main" > "$ADA_OBJ/uncertain_example.actual"
  awk '
    $0 == "<!-- output of ada/examples/hx_uncertain_example_main.adb -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; marker = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/ada.md | diff - "$ADA_OBJ/uncertain_example.actual" || fail "the uncertainty example output differs from docs/ada.md"
else
  echo "no gprbuild: the Ada example is not built here"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-ht-hx-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm target/wasm/ht-hx.wasm
node wasm/tests/check-types.mjs
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/wasm/fixture_results.tsv
node wasm/tests/replay.mjs
node --test wasm/tests/readme.mjs
node --test wasm/tests/uncertain.mjs wasm/tests/uncertain-docs.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ht-hx.wasm > target/wasm/example.actual
awk '
  $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

step "Excel XLL: Windows build, C lint, registration and fixture replay"
require_tool x86_64-w64-mingw32-gcc
require_tool wine
require_target x86_64-pc-windows-gnu
mkdir -p target/excel-xll
cargo build --offline --locked $J --release --target x86_64-pc-windows-gnu -p ricemath-ht-hx-capi
XLL_INC="-I capi/include -I excel-xll/src"
XLL_WARN="-std=c11 -Wall -Wextra -Wpedantic -Werror"
XLL_LIB=target/x86_64-pc-windows-gnu/release/libricemath_ht_hx_capi.a
python3 -I tools/gen_xll_uncertain.py --check
for f in excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c; do
  x86_64-w64-mingw32-gcc $XLL_WARN $XLL_INC -fanalyzer -c "$f" -o target/excel-xll/check.o
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet "$f" -- --target=x86_64-w64-windows-gnu -std=c11 $XLL_INC -isystem /usr/x86_64-w64-mingw32/include
done
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --platform=win64 --quiet $XLL_INC excel-xll/src/xll.c excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c
x86_64-w64-mingw32-gcc $XLL_WARN $XLL_INC -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" -lws2_32 -luserenv -lbcrypt -lntdll -lsynchronization -o target/excel-xll/hx.xll
x86_64-w64-mingw32-gcc $XLL_WARN $XLL_INC -static-libgcc excel-xll/tests/harness.c excel-xll/tests/docs.c excel-xll/tests/replay.c "$XLL_LIB" -lws2_32 -luserenv -lbcrypt -lntdll -lsynchronization -o target/excel-xll/harness.exe
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/excel-xll/fixture_results.tsv
# The harness needs no display. Avoid display socket paths tied to checkout length.
# LoadLibrary searches beside harness.exe; a Unix absolute path is not a DLL path.
(
  unset DISPLAY WAYLAND_DISPLAY
  # Wine needs a private XDG_RUNTIME_DIR. A short mktemp path under /tmp keeps the socket path below the AF_UNIX limit.
  XDG_RUNTIME_DIR="$(mktemp -d /tmp/hx-xdg.XXXXXX)"
  chmod 700 "$XDG_RUNTIME_DIR"
  export XDG_RUNTIME_DIR
  WINEPREFIX="$PWD/target/excel-xll/wine" WINEDEBUG=-all wine target/excel-xll/harness.exe hx.xll target/excel-xll/fixture_results.tsv tests/fixtures capi/include/ricemath_hx.h capi/include/ricemath_ht_hx_uncertain.h
  rm -rf "$XDG_RUNTIME_DIR"
)

step "Python: pyo3 extension module pyrmathhthx._native_pyo3 (python/pyo3, own Cargo.lock)"
PYO3_MANIFEST=python/pyo3/Cargo.toml
PYO3_TARGET="$PWD/target/pyo3"
cargo fmt --manifest-path "$PYO3_MANIFEST" --check
CARGO_TARGET_DIR="$PYO3_TARGET" cargo clippy --offline --locked $J --manifest-path "$PYO3_MANIFEST" --all-targets -- -D warnings
CARGO_TARGET_DIR="$PYO3_TARGET" cargo build --offline --locked $J --release --manifest-path "$PYO3_MANIFEST"
test -s "$PYO3_TARGET/release/lib_native_pyo3.so" || fail "the pyo3 build made no cdylib lib_native_pyo3.so"
export RICEMATH_HT_HX_PYO3="$PYO3_TARGET/release/lib_native_pyo3.so"

step "Python: ruff check and ruff format --check (python/)"
ruff check --config tools/lint/ruff.toml python && ruff format --config tools/lint/ruff.toml --check python

step "Python: package tests under pytest (ctypes over the C library)"
mkdir -p target/python
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" RICEMATH_HT_HX_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests

step "Python: wheel build (maturin, pyo3 abi3), install in a fresh virtual environment and replay"
bash tools/python/stage_licences.sh
find target/wheels -maxdepth 1 -name 'pyrmathhthx-*.whl' -delete 2>/dev/null || true
mkdir -p target/wheels target/wheel-test
# maturin builds python/pyo3 into pyrmathhthx._native_pyo3 and packs it with the ctypes layer (python/pyrmathhthx).
(cd python && PYTHONDONTWRITEBYTECODE=1 CARGO_TARGET_DIR="$PYO3_TARGET" maturin build --quiet --release --offline --locked $J \
  --compatibility linux --out ../target/wheels)
python3 -I tools/python/check_wheel_licences.py target/wheels
mapfile -t WHEELS < <(find target/wheels -maxdepth 1 -name 'pyrmathhthx-0.1.2-cp311-abi3-*.whl' | sort)
[ "${#WHEELS[@]}" -eq 1 ] || fail "expected one pyrmathhthx-0.1.2-cp311-abi3-*.whl, found ${#WHEELS[@]}"
case "${WHEELS[0]}" in *-any.whl) fail "the wheel is not a platform wheel: ${WHEELS[0]}" ;; esac
WHEEL_FILES=$(python3 -I -m zipfile -l "${WHEELS[0]}")
for member in pyrmathhthx/_native_pyo3.abi3.so pyrmathhthx/_native.py pyrmathhthx/_functions.py pyrmathhthx/_errors.py pyrmathhthx/__init__.py; do
  grep -qF "$member" <<<"$WHEEL_FILES" || fail "the wheel holds no $member"
done
python3 -m venv --clear --system-site-packages target/wheel-venv
target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "${WHEELS[0]}"
(
  unset RICEMATH_HT_HX_LIB RICEMATH_HT_HX_PYO3 PYTHONPATH
  cd target/wheel-test
  export PYTHONDONTWRITEBYTECODE=1 RICEMATH_HT_HX_RESULTS="$OLDPWD/target/python/fixture_results.tsv"
  "$OLDPWD/target/wheel-venv/bin/python" -I -c 'import importlib.machinery as m, pathlib, sys, pyrmathhthx
native = sys.modules["pyrmathhthx._native_pyo3"]
assert pyrmathhthx._backend is native, pyrmathhthx._backend
p = pathlib.Path(native.__file__).resolve()
assert "wheel-venv" in p.parts, p
assert isinstance(native.__loader__, m.ExtensionFileLoader), native.__loader__
assert pyrmathhthx.counterflow_effectiveness is native.counterflow_effectiveness'
  "$OLDPWD/target/wheel-venv/bin/python" -m pytest -q -p no:cacheprovider --import-mode=importlib --rootdir . "$OLDPWD/python/tests/test_replay.py"
)

step "Python: source package (maturin sdist), contents, install with no C library, replay"
python3 -I tools/gen_keep.py --check
mkdir -p target/sdist-out
find target/sdist-out -maxdepth 1 -name 'pyrmathhthx-*.tar.gz' -delete 2>/dev/null || true
bash tools/python/build_sdist.sh target/sdist-out
python3 -I tools/add_vendor_to_sdist.py target/sdist-out
python3 -I tools/check_sdist.py target/sdist-out
CARGO_TARGET_DIR="$PYO3_TARGET" bash tools/python/sdist_install_check.sh target/sdist-out target/python/fixture_results.tsv
(cd python/pyo3 && CARGO_TARGET_DIR="$PYO3_TARGET" cargo check --offline --locked $J --quiet --no-default-features --features free-threaded)

PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)

step "Perl: perl -c and podchecker (perl/)"
for f in $PERL_FILES; do
  perl -Iperl/lib -c "$f"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  if pod_output=$(podchecker -warnings -warnings "$f" 2>&1); then
    printf '%s\n' "$pod_output"
    if printf '%s\n' "$pod_output" | grep -Eq '^\*\*\* (ERROR|WARNING)'; then exit 1; fi
  else
    printf '%s\n' "$pod_output"
    exit 1
  fi
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
# Validate the syntax of lint exceptions.
perl -e '
  while (<>) {
    next unless /##\s*no\s+critic\b/;
    if (!/## no critic \([A-Za-z]\w*(?:::\w+)*(?:\s+[A-Za-z]\w*(?:::\w+)*)*\) -- \S.*$/) {
      die "$ARGV:$.: lint exception needs named policies and a reason\n";
    }
  }
' $PERL_FILES
perlcritic --profile perl/.perlcriticrc $PERL_FILES

step "Perl: perltidy -st shows no change"
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests and standalone CPAN tarball under prove (t/21-dist.t)"
cargo build --offline --locked $J --release -p ricemath-ht-hx-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" RICEMATH_HT_HX_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "R: install the package from a copy and run testthat (r/)"
rm -rf target/r-build target/r-lib
mkdir -p target/r-build target/r-lib
cp -R r/. target/r-build/
RICEMATH_HT_HX_INCLUDE="$PWD/capi/include" RICEMATH_HT_HX_LIBDIR="$PWD/target/release" \
  R CMD INSTALL --no-docs --library="$PWD/target/r-lib" target/r-build
R_LIBS="$PWD/target/r-lib" RICEMATH_HT_HX_RESULTS="$PWD/target/perl/fixture_results.tsv" \
  Rscript -e 'library(testthat); library(ricemathhthx); test_dir("r/tests/testthat", reporter = "summary", stop_on_failure = TRUE)'

step "Fortran: build and fpm tests from a copy (fortran/), example output as in the README"
require_tool gfortran
require_tool fpm
mkdir -p target/fortran/lib
FORTRAN_DIR=$(mktemp -d "$PWD/target/fortran/build.XXXXXX")
cp -r fortran/fpm.toml fortran/src fortran/test fortran/example "$FORTRAN_DIR/"
cp target/release/libricemath_ht_hx_capi.a target/fortran/lib/
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/fortran/fixture_results.tsv
FORTRAN_FLAGS="-std=f2018 -Wall -Wextra -Werror -fimplicit-none -fcheck=all"
python3 -I tools/gen_fortran_uncertain.py --check
(cd "$FORTRAN_DIR" && RICEMATH_HT_HX_RESULTS="$OLDPWD/target/fortran/fixture_results.tsv" \
  RICEMATH_HT_HX_UNCERTAIN_REFERENCE="$OLDPWD/tests/data/uncertain_reference.tsv" \
  RICEMATH_HT_HX_DATA="$OLDPWD/tests/data" \
  fpm test --flag "$FORTRAN_FLAGS" --link-flag "-L$OLDPWD/target/fortran/lib")
awk '
  $0 == "<!-- expected output of fortran/example/rate_exchanger.f90 -->" { marker = 1; next }
  marker && $0 == "```text" { block = 1; marker = 0; next }
  block && $0 == "```" { exit }
  block { print }
' fortran/README.md > target/fortran/example.expected
test -s target/fortran/example.expected
(cd "$FORTRAN_DIR" && fpm build --flag "$FORTRAN_FLAGS" --link-flag "-L$OLDPWD/target/fortran/lib" >/dev/null &&
  fpm run --example rate_exchanger --flag "$FORTRAN_FLAGS" --link-flag "-L$OLDPWD/target/fortran/lib" > example.actual)
diff -u target/fortran/example.expected "$FORTRAN_DIR/example.actual"

step "COBOL: generated copybooks current; -U entries, reference table, notes and examples (cobol/)"
require_tool cobc
python3 -I cobol/tools/gen_cobol.py --check
cargo test --offline --locked $J --test cobol_uncertain

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check
step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
python3 - <<'CHECK_MATLAB'
import pathlib
import re
for path in pathlib.Path('matlab').rglob('*.m'):
    for line in path.read_text().splitlines():
        if 'mh:ignore_style' in line and not re.search(r'mh:ignore_style -- \S', line):
            raise SystemExit(f'{path}: style exception needs a reason')
        if 'pragma Justify' in line and not re.search(r'Justify\(\w+, "[^"]+", "[^"\s][^"]*"\);', line):
            raise SystemExit(f'{path}: metric exception needs a reason')
CHECK_MATLAB
mh_style --single matlab/
mh_lint --single matlab/
mh_metric --single --ci matlab/
step "MATLAB: MEX gateway C lint"
MATLAB_INC="-Icapi/include -Imatlab/src -Imatlab/generated"
MATLAB_SYSTEM=$(mkoctfile -p OCTINCLUDEDIR)
MATLAB_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer"
gcc -std=c99 $MATLAB_W $MATLAB_INC -isystem "$MATLAB_SYSTEM" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $MATLAB_INC -isystem "$MATLAB_SYSTEM"
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $MATLAB_INC --include="$MATLAB_SYSTEM/mex.h" matlab/src/mex_core.c
step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-ht-hx-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_hthx_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_HT_HX_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly \
  --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess \
  --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
# Validate the syntax of lint exceptions.
python3 - <<'CHECK_EXCEL'
import pathlib
import re
for path in sorted(pathlib.Path('excel').rglob('*')):
    if path.suffix not in {'.ts', '.js', '.mjs'}:
        continue
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if 'eslint-disable' in line and not re.fullmatch(
            r'\s*// eslint-disable-next-line [@\w/-]+(?:,\s*[@\w/-]+)* -- \S.*', line
        ):
            raise SystemExit(f'{path}:{number}: lint exception needs named rules and a reason')
CHECK_EXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
fi

step "Excel: custom functions under Node over the wasm module"
cp target/wasm/ht-hx.wasm target/wasm/ricemath_ht_hx_wasm.wasm
RICEMATH_HT_HX_WASM="$PWD/target/wasm/ricemath_ht_hx_wasm.wasm" \
  RICEMATH_HT_HX_RESULTS="$PWD/target/wasm/fixture_results.tsv" \
  node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
fi

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi

step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi

step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi

step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
