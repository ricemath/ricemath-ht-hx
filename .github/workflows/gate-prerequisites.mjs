import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, mkdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const gate = readFileSync(join(root, 'tools/gate.sh'), 'utf8');
const tools = 'aarch64-linux-gnu-gcc qemu-aarch64 c++ cargo cc clang-tidy cppcheck dotnet eslint g++ gcc go gofumpt goimports golangci-lint java javac javadoc jar maturin mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy podchecker prettier prove python3 R Rscript ruff rustup staticcheck tsc'.split(' ');
const targets = ['aarch64-unknown-linux-gnu', 'thumbv7em-none-eabihf', 'wasm32-unknown-unknown'];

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
    ['AUnit', 'gnatcheck', 'gnatformat', 'gnatprove', 'gprbuild', 'no C files', 'no JavaScript files']);
  assert.doesNotMatch(gate, /^\s*(?:have(?:_go)?\(\)|(?:if|elif) .*\bhave(?:_go)?\b|if .*command -v (?!gpr|gnat)|if .*rustup target)/m);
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
  assert.match(workflow, /^on:\n {2}push:\n {4}branches: \[main, 'dev-\*', 'release\/\*\*'\]\n {4}tags: \['\*\*'\]\n {2}pull_request:\nconcurrency:\n {2}group: gate-\$\{\{ github\.ref \}\}\n/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.equal((workflow.split(/^jobs:$/m)[1].match(/^  \w+:$/gm) || []).length, 1);
  assert.match(workflow, /runs-on: ubuntu-24\.04/);
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
  assert.match(workflow, /node-version: '22\.22\.1'/);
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

// Given gate requirements, when setup commands are read, then each has a provider.
const setup = readFileSync(join(root, '.github/workflows/gate-setup.sh'), 'utf8');
const setupCommands = setup.replace(/\\\n/g, ' ').split('\n')
  .map((line) => line.trim()).filter((line) => line && !line.startsWith('#'));
const gateTools = [...new Set([
  ...gate.match(/for tool in ([\s\S]*?); do\n  require_tool/)[1].replace(/\\\n/g, ' ').trim().split(/\s+/),
  ...[...gate.matchAll(/^require_tool (\S+)$/gm)].map((match) => match[1]),
])];
const gateTargets = [...gate.matchAll(/^require_target (\S+)$/gm)].map((match) => match[1]);
const providers = {
  'aarch64-linux-gnu-gcc': 'gcc-aarch64-linux-gnu', 'qemu-aarch64': 'qemu-user',
  'c++': 'build-essential', cc: 'build-essential', 'g++': 'build-essential', gcc: 'build-essential',
  'clang-tidy': 'clang-tidy', cppcheck: 'cppcheck', mkoctfile: 'octave-dev', octave: 'octave',
  R: 'r-base', Rscript: 'r-base',
  dotnet: 'dotnet-sdk-10.0',
  java: 'openjdk-22-jdk-headless', javac: 'openjdk-22-jdk-headless', javadoc: 'openjdk-22-jdk-headless', jar: 'openjdk-22-jdk-headless',
  gfortran: 'gfortran', fpm: 'fpm', cobc: 'gnucobol',
  perlcritic: 'libperl-critic-perl', perltidy: 'perltidy',
  'x86_64-w64-mingw32-gcc': 'gcc-mingw-w64-x86-64', wine: 'wine',
  maturin: 'maturin', ruff: 'ruff', mh_lint: 'miss_hit', mh_metric: 'miss_hit', mh_style: 'miss_hit',
  eslint: 'eslint', prettier: 'prettier', tsc: 'typescript',
  gofumpt: 'mvdan.cc/gofumpt', goimports: 'golang.org/x/tools/cmd/goimports',
  staticcheck: 'honnef.co/go/tools/cmd/staticcheck',
  'golangci-lint': 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint',
};
// These commands ship with ubuntu-24.04 or the pinned workflow toolchains.
const bundled = new Set(['cargo', 'rustup', 'go', 'node', 'perl', 'podchecker', 'prove', 'python3']);
function hasProvider(commands, provider) {
  return commands.some((line) => /^(sudo apt-get --snapshot \d{8}T\d{6}Z install|python3 -m pip install|npm install|go install)\b/.test(line)
    && line.split(/\s+/).some((word) => word === provider || word.startsWith(`${provider}=`) || word.startsWith(`${provider}@`)));
}
function checkSetup(commands) {
  for (const tool of gateTools) {
    if (bundled.has(tool)) continue;
    assert.ok(providers[tool] && hasProvider(commands, providers[tool]), `setup must install ${tool}`);
  }
  for (const target of gateTargets) {
    assert.ok(commands.some((line) => line.startsWith('rustup target add ') && line.split(/\s+/).includes(target)),
      `setup must install ${target}`);
  }
  for (const component of ['rustfmt', 'clippy']) {
    assert.ok(commands.some((line) => line.startsWith('rustup component add ') && line.split(/\s+/).includes(component)),
      `setup must install ${component}`);
  }
  for (const [module, provider] of Object.entries({
    'FFI::Platypus': 'libffi-platypus-perl', 'Test2::V0': 'libtest2-suite-perl',
    pytest: 'pytest', pip: 'python3-pip', venv: 'python3-venv', 'Python headers': 'python3-dev',
    typescript: 'typescript', 'typescript-eslint': 'typescript-eslint', '@types/node': '@types/node',
  })) assert.ok(hasProvider(commands, provider), `setup must install ${module}`);
  for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
    assert.ok(commands.some((line) => line === (manifest === 'Cargo.toml'
      ? 'cargo fetch --locked' : `cargo fetch --locked --manifest-path ${manifest}`)),
    `setup must fetch ${manifest}`);
  }
}
test('setup covers every gate prerequisite and both Cargo.lock files', () => checkSetup(setupCommands));

// Given an install removed from setup, when coverage runs, then it names the missing tool.
for (const provider of new Set(Object.values(providers))) {
  const tool = gateTools.find((name) => providers[name] === provider);
  test(`setup without ${tool} fails and names the tool`, () => {
    const mutated = setupCommands.map((line) => line.split(/\s+/)
      .filter((word) => word !== provider && !word.startsWith(`${provider}=`) && !word.startsWith(`${provider}@`)).join(' '));
    const firstTool = gateTools.find((name) => providers[name] === provider);
    assert.throws(() => checkSetup(mutated), { message: `setup must install ${firstTool}` });
  });
}
for (const target of gateTargets) {
  test(`setup without ${target} fails and names the target`, () => {
    assert.throws(() => checkSetup(setupCommands.map((line) => line.replace(target, ''))),
      { message: `setup must install ${target}` });
  });
}

// Given installed packages, when setup is checked, then their versions are fixed.
function checkPins(commands) {
  const apt = commands.filter((line) => line.startsWith('sudo apt-get '));
  assert.equal(apt.length, 2, 'setup needs an archive update and install');
  for (const line of apt) assert.match(line, /--snapshot 20261201T000000Z /, 'distribution tools need a fixed snapshot');
  for (const line of commands) {
    if (line.startsWith('python3 -m pip install ')) {
      for (const word of line.split(/\s+/).slice(4).filter((word) => !word.startsWith('--'))) {
        assert.match(word, /^[a-z_]+==\d+\.\d+\.\d+$/, `Python version must be fixed: ${word}`);
      }
    }
    if (line.startsWith('npm install ')) {
      const packages = line.slice(line.indexOf('--package-lock=false') + '--package-lock=false'.length).trim().split(/\s+/);
      for (const word of packages) assert.match(word, /^(@[\w-]+\/)?[\w-]+@\d+\.\d+\.\d+$/, `Node version must be fixed: ${word}`);
    }
    if (line.startsWith('go install ')) assert.match(line, /@v\d+\.\d+\.\d+$/, `Go version must be fixed: ${line}`);
  }
}
test('setup fixes package versions and the distribution archive', () => checkPins(setupCommands));
for (const token of ['maturin==1.16.0', 'typescript@5.9.3', 'mvdan.cc/gofumpt@v0.8.0', '20261201T000000Z']) {
  test(`setup rejects an unpinned ${token}`, () => {
    const unpinned = token.split(/==|@v|@/)[0];
    assert.throws(() => checkPins(setupCommands.map((line) => line.replace(token, unpinned === token ? 'latest' : unpinned))));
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

for (const name of ['ci.yml', 'release-ci.yml']) {
  test(`${name} uses fixed gate toolchains on ubuntu-24.04`, () => {
    const workflow = readFileSync(join(root, '.github/workflows', name), 'utf8');
    const job = workflow.split(/\n  (?:gate|check):\n/)[1].split(/\n  [\w-]+:\n/)[0];
    assert.match(job, /runs-on: ubuntu-24\.04/);
    assert.match(job, /env:\n\s+RUSTUP_TOOLCHAIN: 1\.100\.1/, 'the pinned toolchain must override rust-toolchain.toml');
    assert.match(job, /(?:toolchain: |toolchain install )1\.100\.1/);
    assert.match(job, /node-version: '22\.22\.1'/);
    assert.match(job, /go-version: '1\.26\.11'/);
    assert.match(job, /bash .github\/workflows\/gate-setup.sh/);
    assert.doesNotMatch(job, /secrets\./);
  });
}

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

// Given a missing module or lockfile fetch, when coverage runs, then it identifies it.
for (const [name, provider] of [
  ['FFI::Platypus', 'libffi-platypus-perl'], ['Test2::V0', 'libtest2-suite-perl'],
  ['pytest', 'pytest'], ['pip', 'python3-pip'], ['venv', 'python3-venv'], ['Python headers', 'python3-dev'],
  ['typescript-eslint', 'typescript-eslint'], ['@types/node', '@types/node'],
]) {
  test(`setup without module ${name} fails`, () => {
    const mutated = setupCommands.map((line) => line.split(/\s+/)
      .filter((word) => word !== provider && !word.startsWith(`${provider}=`) && !word.startsWith(`${provider}@`)).join(' '));
    assert.throws(() => checkSetup(mutated), { message: `setup must install ${name}` });
  });
}
for (const manifest of ['Cargo.toml', 'python/pyo3/Cargo.toml']) {
  test(`setup without fetch for ${manifest} fails`, () => {
    const fetch = manifest === 'Cargo.toml' ? 'cargo fetch --locked' : `cargo fetch --locked --manifest-path ${manifest}`;
    assert.throws(() => checkSetup(setupCommands.filter((line) => line !== fetch)),
      { message: `setup must fetch ${manifest}` });
  });
}
