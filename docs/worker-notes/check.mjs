import { readFileSync } from 'node:fs';
import { load, HtHxError } from '../../wasm/js/ht-hx.js';

const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm'));
console.log(m.version, Object.keys(m).join(','), m.functionNames.length);
console.log(m.f64.counterflowEffectiveness(2, 0.5), m.f32.crossflowBothMixedPeak(0.5), m.f64.rate(2, 2, 100, 20, 2, 3, 4));
for (const f of [() => m.f64.counterflowEffectiveness(-1, 0.5), () => m.f64.call('nope', [1])]) {
  try { f(); } catch (e) { console.log(e instanceof HtHxError, e.status, e.code, e.input, e.reason); }
}
const d = readFileSync('wasm/js/ht-hx.d.ts', 'utf8');
const body = d.split('export interface Functions {')[1].split('\n}')[0];
const dm = [...body.matchAll(/^ {2}(\w+)\(/gm)].map((x) => x[1]).sort();
const jm = Object.keys(m.f64).filter((k) => k !== 'call').sort();
console.log(JSON.stringify(dm) === JSON.stringify(jm), jm.length);
