// Given the two JavaScript pages, when they are read, then the plain call comes first, with no word about
// uncertainty before the later own section, and the section has the notes the row asks for.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

for (const [path, plainHeading] of [['wasm/js/README.md', '## Quick start'], ['docs/wasm.md', '## Example']]) {
  test(`${path}: plain first, uncertainty in a later section of its own`, () => {
    const text = readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
    const at = text.indexOf('\n## Uncertain inputs\n');
    assert.ok(at > 0, 'the section exists');
    assert.ok(text.indexOf(`\n${plainHeading}\n`) < at, 'the plain call comes first');
    assert.doesNotMatch(text.slice(0, at), /uncertain|stdDev|std_dev/i, 'no word about uncertainty before the section');
    const rest = text.slice(at + 1);
    const section = rest.slice(0, (rest.slice(3).search(/\n## /) + 3) || undefined);
    assert.match(section, /independent/);
    assert.match(section, /gradient/);
    assert.match(section, /Plain calls do not change/);
  });
}
