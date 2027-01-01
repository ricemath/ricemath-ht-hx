// Replay the JavaScript user page after the gate builds the C and WebAssembly libraries.
// The C page tests share this entry point so the gate checks both pages.
import '../../capi/tests/user-page.mjs';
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

const SECTIONS = ['# @ricemath/ht-hx, for JavaScript and TypeScript', '## Install', '## Quick start',
  '## Functions', '## Errors', '## Number types', '## Accuracy', '## Uncertain inputs', '## Release notes', '## Help',
  '## Technical notes'];

// Given the page examples, when Node runs each block, then its output matches the following text block.
test('all JavaScript examples run on the built package and print the documented output', () => {
  const pkg = join(work, 'node_modules/@ricemath/ht-hx');
  mkdirSync(pkg, { recursive: true });
  for (const f of ['package.json', 'ht-hx.js', 'ht-hx.d.ts', 'number-forms.js', 'number-forms.d.ts']) copyFileSync(join(root, 'wasm/js', f), join(pkg, f));
  copyFileSync(join(root, 'target/wasm/ht-hx.wasm'), join(pkg, 'ht-hx.wasm'));
  const examples = [...readme.matchAll(/^([ ]*)```js\n((?:(?!^[ ]*```)[\s\S])*?)^\1```\n\s*```text\n((?:(?!^[ ]*```)[\s\S])*?)^\1```/gms)];
  assert.equal(examples.length, 56, 'two Node programs, browser program, 50 function examples, two uncertain examples and one number forms example');
  const prelude = "import { load } from '@ricemath/ht-hx';\nconst m = await load();\n";
  for (const [index, match] of examples.entries()) {
    const [, indent, source, output] = match;
    const dedent = (s) => s.split('\n').map((line) => line.startsWith(indent) ? line.slice(indent.length) : line).join('\n');
    const code = dedent(source);
    // Replay the browser's fetch locally through the same ArrayBuffer/load path, without a network call.
    const browser = code.includes("fetch('/assets/ht-hx.wasm')");
    const fetch = browser ? "import { readFile } from 'node:fs/promises';\nglobalThis.fetch = async () => ({ arrayBuffer: async () => Uint8Array.from(await readFile(new URL('./node_modules/@ricemath/ht-hx/ht-hx.wasm', import.meta.url))).buffer });\n" : '';
    const file = join(work, `example-${index}.mjs`);
    writeFileSync(file, fetch + (code.includes('import ') ? '' : prelude) + code);
    const actual = execFileSync('node', [file], { cwd: work, encoding: 'utf8', timeout: 10000 });
    assert.equal(actual, dedent(output), `JavaScript example ${index + 1}`);
  }
});

// Given the page, when its headings are read, then the required user sections occur in order.
test('the sections are in the order of the row and the footer ends the page', () => {
  const found = lines.filter((l) => /^#{1,2} /.test(l));
  assert.deepEqual(found, SECTIONS);
  assert.ok(readme.trimEnd().endsWith('<!-- user-page -->'));
});

// Given the function index, when its links are checked, then local anchors resolve and other links use https.
test('every link uses https or an existing local anchor and no line names the old repository', () => {
  const bad = [];
  const anchors = new Set(lines.filter((l) => /^#{1,6} /.test(l))
    .map((l) => l.replace(/^#+ /, '').toLowerCase().replace(/[^\w -]/g, '').replace(/ /g, '-')));
  lines.forEach((l, i) => {
    if (l.includes('ricemath-ht-hx-rust')) bad.push(`line ${i + 1} names ricemath-ht-hx-rust`);
    for (const m of l.matchAll(/\]\(([^)]*)\)/g)) {
      if (m[1].startsWith('#')) {
        if (!anchors.has(m[1].slice(1))) bad.push(`line ${i + 1} has a missing anchor: ${m[1]}`);
      } else if (!m[1].startsWith('https://')) bad.push(`line ${i + 1} has a link that is not https://: ${m[1]}`);
    }
  });
  assert.deepEqual(bad, []);
  assert.ok(readme.includes('https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/wasm.md'));
});
