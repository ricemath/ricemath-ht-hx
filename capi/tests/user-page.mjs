// Run through wasm/tests/readme.mjs after the gate builds the release C library.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { after, test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const page = readFileSync(join(root, 'docs/c-api.md'), 'utf8');
const work = mkdtempSync(join(tmpdir(), 'ht-hx-c-page-'));
after(() => rmSync(work, { recursive: true, force: true }));

// Given the C page, when each example is compiled and run, then its output equals the next text block.
test('all C page examples compile and print the documented output', () => {
  const examples = [...page.matchAll(/^([ ]*)```c\n((?:(?!^[ ]*```)[\s\S])*?)^\1```\n\s*```text\n((?:(?!^[ ]*```)[\s\S])*?)^\1```/gms)];
  assert.equal(examples.length, 51, 'two complete programs and 49 function examples');
  let source = '#include "ricemath_hx.h"\n#include <stdio.h>\n';
  const expected = [];
  for (const [index, match] of examples.entries()) {
    const [, indent, code, output] = match;
    const dedent = (s) => s.split('\n').map((line) => line.startsWith(indent) ? line.slice(indent.length) : line).join('\n');
    const body = dedent(code);
    source += body.includes('int main(void)')
      ? body.replace('int main(void)', `static int example_${index}(void)`) + '\n'
      : `static int example_${index}(void) {\n${body}\nreturn 0;\n}\n`;
    expected.push(dedent(output));
  }
  source += 'int main(void) {\n';
  for (const index of examples.keys()) source += `if (example_${index}() != 0) return 1;\n`;
  source += 'return 0;\n}\n';
  const file = join(work, 'examples.c');
  const executable = join(work, 'examples');
  writeFileSync(file, source);
  execFileSync('cc', ['-std=c99', '-Wall', '-Wextra', '-Werror', '-pedantic', '-I', join(root, 'capi/include'),
    file, join(root, 'target/release/libricemath_ht_hx_capi.a'), '-ldl', '-lpthread', '-lm', '-o', executable],
  { encoding: 'utf8', timeout: 20000 });
  assert.equal(execFileSync(executable, { encoding: 'utf8', timeout: 10000 }), expected.join(''));
});
