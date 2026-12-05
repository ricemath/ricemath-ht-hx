import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = 'c++ cargo cc clang-tidy cppcheck eslint g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prettier prove python3 ruff rustup staticcheck tsc'.split(' ');
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

function sandbox(run) {
  const dir = mkdtempSync(join(tmpdir(), 'hx-gate-'));
  try { run(dir); } finally { rmSync(dir, { recursive: true, force: true }); }
}

function runGate(dir, missing = '', extraEnv = {}) {
  const bin = join(dir, 'bin');
  mkdirSync(bin);
  symlinkSync('/usr/bin/dirname', join(bin, 'dirname'));
  for (const tool of tools.filter((name) => name !== missing)) {
    let body = 'exit 0';
    if (tool === 'cargo') body = 'case "$*" in "fmt --version"|"clippy --version") [ "$FAIL_COMPONENT" != "${1}" ]; exit $?;; esac\necho "unexpected cargo invocation" >&2\nexit 73';
    if (tool === 'rustup') body = 'if [ "$FAIL_RUSTUP" = 1 ]; then exit 9; fi\nprintf "%s\\n" "$TARGETS"';
    if (tool === 'perl') body = 'case "$*" in *"$MISSING_MODULE"*) [ -z "$MISSING_MODULE" ] || exit 9;; esac';
    if (tool === 'node') body = '[ "$MISSING_MODULE" != "${@: -1}" ]';
    if (tool === 'python3') body = '[ "$MISSING_MODULE" != pytest ]';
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
  assert.ok(result.stderr.includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`missing tool ${tool} fails before cargo`, () => sandbox((dir) => {
    failure(runGate(dir, tool), `required tool ${tool} is not installed`);
  }));
}
for (const target of targets) {
  test(`missing target ${target}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { TARGETS: targets.filter((name) => name !== target).join('\n') }),
      `required Rust target ${target} is not installed (rustup target add ${target})`);
  }));
}
test('rustup failure', () => sandbox((dir) => {
  failure(runGate(dir, '', { FAIL_RUSTUP: '1' }), 'cannot list installed Rust targets');
}));
for (const module of ['FFI::Platypus', 'Test2::V0', 'pytest']) {
  test(`missing module ${module}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { MISSING_MODULE: module }),
      `required ${module === 'pytest' ? 'Python' : 'Perl'} module ${module} is missing`);
  }));
}

// Given a missing Excel module, when the gate starts, then it fails before builds.
for (const module of ['typescript', 'typescript-eslint', '@types/node']) {
  test(`missing Node module ${module}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { MISSING_MODULE: module }),
      `required Node module ${module} is missing`);
  }));
}

for (const [command, component] of [['fmt', 'rustfmt'], ['clippy', 'clippy']]) {
  test(`missing Rust component ${component}`, () => sandbox((dir) => {
    failure(runGate(dir, '', { FAIL_COMPONENT: command }),
      `required Rust component ${component} is not installed`);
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

test('only repository-file guards may skip checks', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED'));
  assert.deepEqual(skips.map((line) => line.match(/SKIPPED: ([^"]+)/)?.[1]).sort(),
    ['no C files', 'no JavaScript files']);
  assert.doesNotMatch(gate, /^\s*(?:have(?:_go)?\(\)|(?:if|elif) .*\bhave(?:_go)?\b|if .*command -v|if .*rustup target)/m);
});

test('CI installs prerequisites and runs the regression tests before the gate', () => {
  const workflow = readFileSync(join(root, '.github/workflows/release-ci.yml'), 'utf8');
  const job = workflow.split('\n  gate:')[1].split('\n  native:')[0];
  const commands = [...job.matchAll(/- run: (.+)/g)].map((match) => match[1]);
  assert.deepEqual(commands, [
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
  assert.match(job, /go-version: '1\.26\.11'\n\s+cache: false/);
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

test('push and pull request workflow installs Rust and runs the gate', () => {
  const workflow = readFileSync(join(root, '.github/workflows/ci.yml'), 'utf8');
  assert.match(workflow, /^name: gate\n/m);
  assert.match(workflow, /^on: \[push, pull_request\]$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.equal((workflow.match(/^  \w+:$/gm) || []).length, 1);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /node-version: 22/);
  assert.match(workflow, /go-version: '1\.26\.11'\n\s+cache: false/);
  const commands = [...workflow.matchAll(/^\s+- run: (.+)$/gm)].map((match) => match[1]);
  assert.deepEqual(commands, [
    'rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
    'rustup default 1.100.1',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
  const actions = workflow.split('\n').filter((line) => line.includes('uses:'));
  assert.equal(actions.length, 3);
  for (const line of actions) {
    assert.match(line, /uses: actions\/[a-z-]+@[0-9a-f]{40} # v\d+\.\d+\.\d+$/);
  }
});
