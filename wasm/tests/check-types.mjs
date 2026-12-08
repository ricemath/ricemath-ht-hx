// Check the handwritten declarations against the loaded public API without dependencies.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as wrapper from '../js/ht-hx.js';

const js = readFileSync(new URL('../js/ht-hx.js', import.meta.url), 'utf8');
const declarations = readFileSync(new URL('../js/ht-hx.d.ts', import.meta.url), 'utf8');
const names = (text, pattern) => Array.from(text.matchAll(pattern), (m) => m[1]).sort();
assert.doesNotMatch(js, /export\s*(?:\{|default\b)/);
const exported = /^export\s+(?:async\s+)?(?:const|class|function)\s+(\w+)/gm;
assert.deepEqual(names(js, exported), Object.keys(wrapper).sort());
assert.deepEqual(names(declarations, exported), Object.keys(wrapper).sort());
const m = await wrapper.load(readFileSync(process.argv[2] ?? 'target/wasm/ht-hx.wasm'));
const body = declarations.match(/export interface Functions\s*\{([^}]+)\}/)?.[1];
assert.ok(body, 'Functions interface exists');
const members = names(body, /^\s+(\w+)\(/gm);
assert.deepEqual([...members, 'call'].sort(), Object.keys(m.f64).sort());
assert.deepEqual(Object.keys(m.f32).sort(), Object.keys(m.f64).sort());
assert.match(declarations, /interface Precision extends Functions\s*\{\s*\/\*\*[^]*?\*\/\s*call\(/);
const pkg = JSON.parse(readFileSync(new URL('../js/package.json', import.meta.url), 'utf8'));
assert.equal(pkg.private, undefined, 'the package is publishable');
for (const key of ['dependencies', 'devDependencies', 'peerDependencies', 'optionalDependencies']) {
  assert.equal(Object.keys(pkg[key] ?? {}).length, 0, key);
}
console.log(`types check: ${Object.keys(wrapper).length} value exports, ${members.length} functions`);
