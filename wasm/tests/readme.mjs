// The npm page: run the first Node example of wasm/js/README.md on the built module and check its comments,
// the section order and the links.
// Run from the repository root after the WebAssembly build step: node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const readme = readFileSync(join(root, 'wasm/js/README.md'), 'utf8');
const lines = readme.split('\n');
const work = mkdtempSync(join(tmpdir(), 'ht-hx-readme-'));
after(() => rmSync(work, { recursive: true, force: true }));

const SECTIONS = ['# @ricemath/ht-hx', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence'];

/** The first code block after the heading `## Example (Node)`. */
function nodeExample() {
  const start = lines.indexOf('## Example (Node)');
  assert.notEqual(start, -1, 'README has the section "## Example (Node)"');
  const open = lines.findIndex((l, i) => i > start && l.startsWith('```js'));
  assert.notEqual(open, -1, 'the section has a js code block');
  const close = lines.findIndex((l, i) => i > open && l.startsWith('```'));
  return lines.slice(open + 1, close).join('\n');
}

test('the first Node example runs on the built package and prints its comments', () => {
  const pkg = join(work, 'node_modules/@ricemath/ht-hx');
  mkdirSync(pkg, { recursive: true });
  for (const f of ['package.json', 'ht-hx.js', 'ht-hx.d.ts']) copyFileSync(join(root, 'wasm/js', f), join(pkg, f));
  copyFileSync(join(root, 'target/wasm/ht-hx.wasm'), join(pkg, 'ht-hx.wasm'));
  const code = nodeExample();
  const expected = code.split('\n').filter((l) => l.includes('console.log(') && l.includes('// '))
    .map((l) => l.slice(l.lastIndexOf('// ') + 3).trim());
  assert.ok(expected.length >= 2, 'the example has expected output in comments');
  const file = join(work, 'example.mjs');
  writeFileSync(file, code + '\n');
  const out = execFileSync('node', [file], { cwd: work, encoding: 'utf8' });
  assert.deepEqual(out.trimEnd().split('\n'), expected);
});

test('the sections are in the order of the row', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
});

test('every link starts with https:// and no line names the old repository', () => {
  const bad = [];
  lines.forEach((l, i) => {
    if (l.includes('ricemath-ht-hx-rust')) bad.push(`line ${i + 1} names ricemath-ht-hx-rust: ${l}`);
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) {
      if (!m[1].startsWith('https://')) bad.push(`line ${i + 1} has a link that is not https://: ${m[1]}`);
    }
  });
  assert.deepEqual(bad, []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-ht-hx/blob/HEAD/docs/wasm.md'));
});
