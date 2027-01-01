import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = 'aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cobc cppcheck dotnet fpm eslint g++ gcc gfortran gnatcheck gnatformat gnatprove go gofumpt goimports golangci-lint gprbuild gprls java javac javadoc jar kotlinc maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy php pkg-config podchecker prettier prove python3 R Rscript ruff rustup staticcheck swift swiftc tsc wine x86_64-w64-mingw32-gcc'.split(' ');
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), 'hx-gate-'));
  try { run(dir); } finally { rmSync(dir, { recursive: true, force: true }); }
}

function runGate(dir, missing = '', extraEnv = {}) {
  const absent = missing.split(' ');
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  for (const tool of tools.filter((name) => !absent.includes(name))) {
    let body = 'exit 0';
    if (tool === 'cargo') body = 'case "$*" in "fmt --version"|"clippy --version") [ "$FAIL_COMPONENT" != "${1}" ]; exit $?;; esac\necho "unexpected cargo invocation" >&2\nexit 73';
    if (tool === 'rustup') body = 'if [ "$FAIL_RUSTUP" = 1 ]; then exit 9; fi\nprintf "%s\\n" "$TARGETS"';
    if (tool === 'perl') body = 'case "$*" in *"$MISSING_MODULE"*) [ -z "$MISSING_MODULE" ] || exit 9;; esac';
    if (tool === 'node') body = '[ "$MISSING_MODULE" != "${@: -1}" ]';
    if (tool === 'python3') body = '[ "$MISSING_MODULE" != pytest ]';
    if (tool === 'Rscript') body = '[ "$MISSING_MODULE" != testthat ]';
    writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
    chmodSync(join(bin, tool), 0o755);
  }
  return spawnSync('/bin/bash', [join(root, 'tools/gate.sh')], {
    encoding: 'utf8', timeout: 5000,
    env: { HOME: dir, PATH: bin, RICEMATH_JS_TOOLS: join(dir, 'js-tools'), TARGETS: targets.join('\n'), FAIL_RUSTUP: '', MISSING_MODULE: '', FAIL_COMPONENT: '', ...extraEnv },
  });
}

function failure(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => sandbox((dir) => {
    failure(runGate(dir, tool), `MISSING TOOL: ${tool}\n`);
  }));
}
// Given a PATH without two tools, when the gate starts, then one run names both.
test('all missing tools are named at one time', () => sandbox((dir) => {
  const result = runGate(dir, 'gprbuild swift');
  failure(result, 'MISSING TOOL: gprbuild\n');
  assert.ok(result.stderr.includes('MISSING TOOL: swift\n'), result.stderr);
}));
for (const target of targets) {
  test(`missing target ${target}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { TARGETS: targets.filter((name) => name !== target).join('\n') }),
      `MISSING TOOL: Rust target ${target} (rustup target add ${target})`);
  }));
}
test('rustup failure', () => sandbox((dir) => {
  failure(runGate(dir, '', { FAIL_RUSTUP: '1' }), 'cannot list installed Rust targets');
}));
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`missing module ${module}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { MISSING_MODULE: module }),
      `MISSING TOOL: ${module === 'pytest' ? 'Python' : 'Perl'} module ${module}`);
  }));
}

// Given an absent R package, when startup checks run, then it is named before builds.
test('missing R package testthat', () => sandbox((dir) => {
  failure(runGate(dir, '', { MISSING_MODULE: 'testthat' }), 'MISSING TOOL: R package testthat');
}));

// Given gnatcheck in its dedicated folder, when startup checks run, then it is found.
test('gnatcheck dedicated folder is searched before checking tools', () => sandbox((dir) => {
  const bin = join(dir, '.local/opt/gnatcheck/gate-bin');
  mkdirSync(bin, { recursive: true });
  writeFileSync(join(bin, 'gnatcheck'), '#!/bin/bash\nexit 0\n');
  chmodSync(join(bin, 'gnatcheck'), 0o755);
  const result = runGate(dir, 'gnatcheck swift');
  failure(result, 'MISSING TOOL: swift\n');
  assert.ok(!result.stderr.includes('MISSING TOOL: gnatcheck'), result.stderr);
}));

// Given review scoping and a missing program, when the gate starts, then preflight fails first.
test('review scoping cannot bypass startup prerequisites', () => sandbox((dir) => {
  failure(runGate(dir, 'python3 swift', { SKYBUILD_REVIEW_BASE: 'unused' }), 'MISSING TOOL: python3\n');
}));

// Given a missing Excel module, when the gate starts, then it fails before builds.
for (const module of ['typescript', 'typescript-eslint', '@types/node']) {
  test(`missing Node module ${module}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { MISSING_MODULE: module }),
      `MISSING TOOL: Node module ${module}`);
  }));
}

for (const [command, component] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing Rust component ${component}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { FAIL_COMPONENT: command }),
      `MISSING TOOL: Rust component ${component}`);
  }));
}
test('all prerequisites present reaches build checks', () => sandbox((dir) => {
  const result = runGate(dir);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
}));

for (const [name, line, status] of [
  ['unpinned action', '      - uses: actions/checkout@v4', 1],
  ['pinned action', '      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2', 0],
  ['no workflows', null, 0],
]) {
  test(name, () => sandbox((dir) => {
    if (line !== null) {
      mkdirSync(join(dir, '.github/workflows'), { recursive: true });
      writeFileSync(join(dir, '.github/workflows/test.yml'), `${line}\n`);
    }
    const block = gate.match(/step "workflow actions are pinned by full commit hash"\n([\s\S]*?)(?=\nstep ")/);
    assert.ok(block, 'gate must check action pins');
    const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${block[1]}`], {
      cwd: dir, encoding: 'utf8', timeout: 5000,
    });
    assert.equal(result.status, status, result.stdout + result.stderr);
  }));
}

test('no line of the gate scripts says SKIPPED for a missing tool', () => {
  for (const file of ['tools/gate.sh', 'tools/lint.sh', 'kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
    assert.doesNotMatch(readFileSync(join(root, file), 'utf8'), /SKIPPED/, file);
  }
  assert.doesNotMatch(gate, /^\s*(?:have(?:_go)?\(\)|(?:if|elif) .*\bhave(?:_go)?\b|if .*command -v (?!gpr|gnat|node|rustup|perl|Rscript|python3|cargo)|if .*rustup target)/m);
});

// Given the gate job, when a workflow is read, then it runs in the shared gate image by digest.
const gateImage = 'ghcr.io/ricemath/ricemath-gate@sha256:ad930e5e98f76171649eafdd00cad7a1fdb547d96f7a3e5f65a85d20c2404bc9';
const gateCommands = [
  'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
  'bash .github/workflows/gate-setup.sh',
  'node --test .github/workflows/gate-prerequisites.mjs',
  'nice -n 10 tools/gate.sh',
];
function gateJob(workflow) {
  return workflow.split(/\n  gate:\n/)[1].split(/\n  [\w-]+:\n/)[0];
}
function checkGateJob(job) {
  assert.match(job, /^    runs-on: ubuntu-24\.04$/m);
  assert.match(job, /^    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}$/m, 'the gate job uses the image by digest');
  assert.ok(job.includes(`image: ${gateImage}`), 'the digest is the one of the shared gate image');
  assert.match(job, /^      - uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0$/m, 'the checkout keeps the full history');
  assert.doesNotMatch(job, /setup-node|setup-go|rust-toolchain|rustup|apt-get|pip install|npm install|go install|secrets\./);
  assert.deepEqual([...job.matchAll(/^\s+- run: (.+)$/gm)].map((match) => match[1]), gateCommands);
}

test('release-ci.yml gate job runs the gate in the shared image', () => {
  checkGateJob(gateJob(readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8')));
});

// Given release files, when the isolated gate step runs, then invalid metadata fails.
function checkReleaseFiles(dir) {
  const block = gate.match(/step "release files: CITATION.cff and .zenodo.json"\n([\s\S]*?)(?=\nstep ")/);
  assert.ok(block, 'gate must check release files');
  return spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${block[1]}`], {
    cwd: dir, encoding: 'utf8', timeout: 5000,
  });
}

for (const field of ['doi', 'orcid', 'date-released']) {
  for (const value of ['""', '"filled"', 'null']) {
    test(`CITATION ${field}: ${value}`, () => sandbox((dir) => {
      const citation = readFileSync(join(root, 'CITATION.cff'), 'utf8');
      writeFileSync(join(dir, 'CITATION.cff'), `${citation}${field}: ${value}\n`);
      writeFileSync(join(dir, '.zenodo.json'), readFileSync(join(root, '.zenodo.json')));
      const result = checkReleaseFiles(dir);
      assert.equal(result.error, undefined);
      assert.equal(result.status, value === '""' ? 0 : 1, result.stdout + result.stderr);
    }));
  }
}

for (const [name, mutate] of [
  ['doi', (data) => { data.doi = 'filled'; }],
  ['publication_date', (data) => { data.publication_date = 'filled'; }],
  ['creator orcid', (data) => { data.creators[0].orcid = 'filled'; }],
  ['second creator orcid', (data) => { data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' }); }],
  ['missing doi', (data) => { delete data.doi; }],
  ['title mismatch', (data) => { data.title = 'another title'; }],
  ['wrong license', (data) => { data.license = 'MIT'; }],
]) {
  test(`Zenodo rejects ${name}`, () => sandbox((dir) => {
    writeFileSync(join(dir, 'CITATION.cff'), readFileSync(join(root, 'CITATION.cff')));
    const metadata = JSON.parse(readFileSync(join(root, '.zenodo.json'), 'utf8'));
    mutate(metadata);
    writeFileSync(join(dir, '.zenodo.json'), JSON.stringify(metadata));
    const result = checkReleaseFiles(dir);
    assert.equal(result.error, undefined);
    assert.equal(result.status, 1, result.stdout + result.stderr);
  }));
}

test('real release files pass the release gate step', () => {
  const result = checkReleaseFiles(root);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('ci.yml gate job runs the gate in the shared image', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate\n/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.equal((workflow.split(/^jobs:$/m)[1].match(/^  \w+:$/gm) || []).length, 1);
  checkGateJob(gateJob(workflow));
});

for (const [name, mutate] of [
  ['a tag instead of a digest', (job) => job.replace(/@sha256:[0-9a-f]{64}/, ':latest')],
  ['a shallow checkout', (job) => job.replace('fetch-depth: 0', 'fetch-depth: 1')],
  ['no safe.directory line', (job) => job.replace(/      - run: git config.*\n/, '')],
  ['a tool installation', (job) => job.replace('      - run: bash', '      - run: sudo apt-get install -y gfortran\n      - run: bash')],
]) {
  test(`gate job rejects ${name}`, () => {
    const job = gateJob(readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8'));
    const changed = mutate(job);
    assert.notEqual(changed, job);
    assert.throws(() => checkGateJob(changed), assert.AssertionError);
  });
}

// Given a file list from a stub cargo, when the isolated package gate step runs, then only the allowed list passes.
const packageList = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
  cwd: root, encoding: 'utf8', timeout: 30000,
}).stdout.trim().split('\n');

function checkPackage(dir, lines, code = 0) {
  const block = gate.match(/step "crates\.io package: file list and size"\n([\s\S]*?)(?=\nstep ")/);
  assert.ok(block, 'gate must check the crates.io package');
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  writeFileSync(join(dir, 'list'), `${lines.join('\n')}\n`);
  writeFileSync(join(bin, 'cargo'), `#!/bin/bash\ncat "${join(dir, 'list')}"\nexit ${code}\n`);
  chmodSync(join(bin, 'cargo'), 0o755);
  const result = spawnSync('/bin/bash', ['-c', `set -euo pipefail\n${block[1]}`], {
    cwd: root, encoding: 'utf8', timeout: 30000, env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
  });
  assert.equal(result.error, undefined);
  return result;
}

test('package list of this repository passes', () => sandbox((dir) => {
  assert.ok(packageList.includes('src/lib.rs'), packageList.join('\n'));
  const result = checkPackage(dir, packageList);
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
}));

test('package list with an extra path fails and names it', () => sandbox((dir) => {
  const result = checkPackage(dir, [...packageList, 'tools/gate.sh']);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /path not allowed in the package: tools\/gate\.sh/);
}));

test('package list without LICENSE-MIT fails', () => sandbox((dir) => {
  const result = checkPackage(dir, packageList.filter((path) => path !== 'LICENSE-MIT'));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /required file missing from the package: LICENSE-MIT/);
}));

test('failing cargo package fails the step', () => sandbox((dir) => {
  const result = checkPackage(dir, packageList, 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
}));

// Given a release workflow, when checked, then it publishes by trusted publishing and no secret is read.
function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n {2}push:\n {4}tags: \["v\*"\]\n {2}workflow_dispatch:\n\n/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.match(workflow, /^permissions:\n {2}contents: read$/m);
  assert.equal((workflow.match(/secrets\./g) || []).length, 0);
  const jobs = workflow.split(/^jobs:$/m)[1].split(/^ {2}(?=[\w-]+:$)/m).slice(1);
  assert.deepEqual(jobs.map((job) => job.split(':')[0]), ['check', 'publish-crate']);
  const [check, publish] = jobs;
  assert.doesNotMatch(check, /id-token/);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(publish, /^ {4}needs: check$/m);
  assert.match(publish, /^ {4}if: startsWith\(github\.ref, 'refs\/tags\/v'\)$/m);
  assert.match(publish, /^ {4}environment: crates-io$/m);
  assert.match(publish, /^ {6}id-token: write$/m);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.match(publish, /id: exists/);
  assert.match(publish, /index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}/);
  const steps = publish.split(/^ {6}- /m).slice(1);
  const publishSteps = steps.filter((step) => /run: cargo publish --locked/.test(step));
  assert.equal(publishSteps.length, 1);
  assert.match(publishSteps[0], /^run: cargo publish --locked\n {8}if: steps\.exists\.outputs\.found == 'false'\n {8}env:\n {10}CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n$/);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.ok(actions.length >= 4);
  for (const line of actions) {
    assert.match(line, /uses: [\w.-]+\/[\w.-]+@[0-9a-f]{40}( # \S+)?$/);
  }
}

test('release workflow publishes from a tag by trusted publishing, with no stored token', () => {
  checkReleaseWorkflow(readFileSync(join(root, '.github/workflows/release.yml'), 'utf8'));
});

// Given a changed release workflow, when it is checked, then the check fails.
for (const [name, mutate] of [
  ['stored secret token', (text) => text.replace('CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}',
    'CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}')],
  ['id-token in the check job', (text) => text.replace('    runs-on: ubuntu-24.04\n    steps:',
    '    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n    steps:')],
  ['no environment', (text) => text.replace('    environment: crates-io\n', '')],
]) {
  test(`release workflow rejects ${name}`, () => {
    const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
    const changed = mutate(workflow);
    assert.notEqual(changed, workflow);
    assert.throws(() => checkReleaseWorkflow(changed), assert.AssertionError);
  });
}

test('release.yml check job uses the fixed toolchain on ubuntu-24.04 and no secret', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release.yml'), 'utf8');
  const job = workflow.split(/\n  check:\n/)[1].split(/\n  [\w-]+:\n/)[0];
  assert.match(workflow, /^ {2}LIB_TOOLCHAIN: 1\.100\.1$/m, 'the pinned toolchain must be set');
  assert.match(job, /runs-on: ubuntu-24\.04/);
  assert.match(job, /toolchain: \$\{\{ env\.LIB_TOOLCHAIN \}\}/);
  assert.doesNotMatch(job, /secrets\./);
});

// Given release-ci.yml, when the platform jobs run, then each one tests the unpacked package.
test('release-ci.yml tests the unpacked package in the native, Alpine and emulated jobs', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
  const jobs = {
    native: workflow.split('\n  native:')[1].split('\n  musl:')[0],
    musl: workflow.split('\n  musl:')[1].split('\n  emulated:')[0],
    emulated: workflow.split('\n  emulated:')[1],
  };
  for (const [name, job] of Object.entries(jobs)) {
    assert.match(job, /cargo package --no-verify --allow-dirty --locked/, `${name} packages the crate`);
    assert.match(job, /tar -xzf/, `${name} unpacks the package`);
    assert.match(job, /package-test|unpacked/, `${name} tests the unpacked folder`);
  }
  for (const name of ['native', 'musl']) {
    assert.match(jobs[name], /expected exactly one \.crate file/, `${name} checks for one .crate file`);
  }
  assert.match(jobs.emulated, /expected exactly one \.crate file/);
  assert.match(jobs.native, /cygpath -u/, 'the Windows path goes through cygpath');
});

// Given gate-setup.sh, when the setup step is read, then it installs no tool and fetches each tracked Cargo.lock.
const setupText = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
const installWords = /\b(apt-get|apt|dpkg|rustup|npm|pip|pip3|go|cargo install|sudo|snap|brew|dotnet|gem|cpanm|curl|wget)\b/;
function checkSetupInstallsNothing(text) {
  const commands = text.split('\n').map((line) => line.trim()).filter((line) => line && !line.startsWith('#'));
  for (const line of commands) assert.doesNotMatch(line, installWords, `setup must install no tool: ${line}`);
  assert.ok(text.includes("git ls-files '*Cargo.lock'"), 'setup fetches every tracked Cargo.lock');
  assert.match(text, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
}
test('gate-setup.sh installs no tool and fetches each tracked Cargo.lock', () => {
  checkSetupInstallsNothing(setupText);
});
test('gate-setup.sh with an installed tool fails and names it', () => {
  const changed = setupText.replace('set -euo pipefail\n', 'set -euo pipefail\nsudo apt-get install -y gfortran\n');
  assert.notEqual(changed, setupText);
  assert.throws(() => checkSetupInstallsNothing(changed), /setup must install no tool: sudo apt-get install -y gfortran/);
});

// Given an offline Cargo job, when its workflow steps are checked, then a locked fetch precedes the offline call.
function checkOfflineCargoFetch(job) {
  const lines = job.split('\n');
  const fetchIndex = lines.findIndex((line) => /\bcargo fetch --locked\b/.test(line));
  const offlineIndex = lines.findIndex((line) => /\bcargo\b.*\s--offline\b/.test(line));
  assert.ok(offlineIndex < 0 || (fetchIndex >= 0 && fetchIndex < offlineIndex),
    'cargo fetch --locked must precede every offline Cargo call');
}

test('nuget.yml fetches locked dependencies before every offline Cargo job and pack script', () => {
  const workflow = readFileSync(join(root, '.github/workflows/nuget.yml'), 'utf8');
  const buildJob = workflow.split('\n  build:\n')[1]?.split('\n  package:\n')[0];
  const packageJob = workflow.split('\n  package:\n')[1];
  assert.ok(buildJob && packageJob, 'NuGet workflow has build and package jobs');
  checkOfflineCargoFetch(buildJob);
  checkOfflineCargoFetch(packageJob);
  assert.ok(packageJob, 'NuGet workflow invokes the pack script');
  const fetchAt = packageJob.indexOf('cargo fetch --locked');
  const packAt = packageJob.indexOf('csharp/pack.sh');
  assert.ok(fetchAt >= 0 && fetchAt < packAt, 'locked fetch precedes csharp/pack.sh');
  assert.match(packageJob, /dtolnay\/rust-toolchain@[0-9a-f]{40}[\s\S]*?toolchain: 1\.100\.1/);
  assert.throws(() => checkOfflineCargoFetch('      - run: cargo build --offline --locked'),
    /cargo fetch --locked must precede/);
});

// Given the merged gate, when prerequisites are inspected, then no removed helper is called.
test('all step prerequisites use the startup check', () => {
  assert.doesNotMatch(gate, /^require_(?:tool|target) /m);
});
