// The npm package: build wasm/js/ with wasm/build-npm.sh, npm pack it, install the tarball offline in a
// temporary folder, import @ricemath/ht-hx from there and check load() against the recorded fixture results.
// Run from the repository root: node --test wasm/tests/package.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync, existsSync, mkdirSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm/js');
const work = mkdtempSync(join(tmpdir(), 'ht-hx-npm-'));
after(() => rmSync(work, { recursive: true, force: true }));
const npmEnv = { ...process.env, npm_config_cache: join(work, 'cache'), npm_config_update_notifier: 'false' };
const npm = (/** @type {string[]} */ args, /** @type {string} */ cwd) =>
  execFileSync('npm', args, { cwd, env: npmEnv, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });

const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const FILES = ['package.json', ...pkg.files].sort();

/** The first f64 row of the recorded results with status 0: function number, arguments and result bits. */
function recordedRow() {
  const tsv = join(root, 'target/wasm/fixture_results.tsv');
  if (!existsSync(tsv)) {
    mkdirSync(join(root, 'target/wasm'), { recursive: true });
    const out = execFileSync('cargo', ['run', '--locked', '--quiet', '-p', 'ricemath-ht-hx-wasm', '--example',
      'fixture_results'], { cwd: root, encoding: 'utf8', maxBuffer: 1 << 28 });
    writeFileSync(tsv, out);
  }
  for (const line of readFileSync(tsv, 'utf8').split('\n')) {
    const [tag, type, fn, , args, expected, status] = line.split('\t');
    if (tag === 'R' && type === 'f64' && status === '0' && !expected.includes(',')) return { fn: Number(fn), args, expected };
  }
  throw new Error('no f64 row with status 0 in the recorded results');
}

const view = new DataView(new ArrayBuffer(8));
const bits = (/** @type {number} */ x) => { view.setFloat64(0, x); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const number = (/** @type {string} */ s) => { view.setBigUint64(0, BigInt(`0x${s}`)); return view.getFloat64(0); };

test('package.json is publishable and its version is the crate version', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/ht-hx');
  const crate = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.version, crate);
  assert.deepEqual([...pkg.files].sort(),
    ['LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'README.md', 'ht-hx.d.ts', 'ht-hx.js', 'ht-hx.wasm', 'number-forms.d.ts', 'number-forms.js']);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
  assert.equal(pkg.repository.directory, 'wasm/js');
  assert.equal(pkg.engines.node, '>=22');
});

test('package.json names the repository of the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert.ok(repository, 'Cargo.toml has a repository field');
  const crate = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'field repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.ok(pkg.homepage?.startsWith(repository), 'field homepage must start with the Cargo.toml repository');
  assert.ok(pkg.bugs?.url?.startsWith(repository), 'field bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'field keywords must be a non-empty list');
  assert.equal(pkg.version, crate, 'field version must equal the Cargo.toml version');
});

test('build-npm.sh output, npm pack file list, offline install, load() and load(bytes)', async () => {
  execFileSync('bash', [join(root, 'wasm/build-npm.sh')], { cwd: root, stdio: ['ignore', 'ignore', 'inherit'] });
  const built = readFileSync(join(root, 'target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm'));
  assert.ok(built.equals(readFileSync(join(js, 'ht-hx.wasm'))), 'wasm/js/ht-hx.wasm is the built module');
  for (const f of ['LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE']) {
    assert.ok(readFileSync(join(root, f)).equals(readFileSync(join(js, f))), `${f} is copied`);
  }
  const ignored = execFileSync('git', ['check-ignore', 'wasm/js/ht-hx.wasm', 'wasm/js/LICENSE-MIT',
    'wasm/js/LICENSE-APACHE', 'wasm/js/NOTICE'], { cwd: root, encoding: 'utf8' }).trim().split('\n');
  assert.equal(ignored.length, 4, 'the copied files are git-ignored');

  const [packed] = JSON.parse(npm(['pack', '--json', '--pack-destination', work], js));
  assert.deepEqual(packed.files.map((/** @type {{path: string}} */ f) => f.path).sort(), FILES);

  const unpacked = join(work, 'unpacked');
  mkdirSync(unpacked);
  execFileSync('tar', ['-xzf', join(work, packed.filename), '-C', unpacked]);
  for (const f of packed.files) {
    const text = readFileSync(join(unpacked, 'package', f.path), 'latin1');
    assert.ok(!text.includes('ricemath-ht-hx-rust'), `packed file ${f.path} must not contain the text "ricemath-ht-hx-rust"`);
  }

  const app = join(work, 'app');
  mkdirSync(app);
  writeFileSync(join(app, 'package.json'), '{"name":"app","private":true,"type":"module"}\n');
  npm(['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
  const entry = createRequire(join(app, 'package.json')).resolve('@ricemath/ht-hx');
  assert.ok(entry.startsWith(join(app, 'node_modules', '@ricemath', 'ht-hx')), entry);
  const wrapper = await import(pathToFileURL(entry).href);

  const row = recordedRow();
  const args = row.args.split(',').map(number);
  const m = await wrapper.load();
  assert.equal(m.functionNames.length, 50);
  assert.equal(bits(m.f64.call(m.functionNames[row.fn], args)), row.expected, 'load() matches the recorded result');
  const m2 = await wrapper.load(readFileSync(join(app, 'node_modules/@ricemath/ht-hx/ht-hx.wasm')));
  assert.equal(bits(m2.f64.call(m2.functionNames[row.fn], args)), row.expected, 'load(bytes) matches the recorded result');
});
