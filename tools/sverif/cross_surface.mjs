// Copyright (c) 2026 Kevin J. Rice
// Independent call transport: retain all bits and compare status and argument names.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { HtHxError, load } from '../../wasm/js/ht-hx.js';
const m = await load(await WebAssembly.compile(readFileSync(process.env.RICEMATH_SVERIF_WASM)));
const view = new DataView(new ArrayBuffer(8));
const number = (s) => { view.setBigUint64(0, BigInt(`0x${s}`)); return view.getFloat64(0); };
const bits = (x) => { view.setFloat64(0, x); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
let count = 0;
for (const line of readFileSync(process.env.RICEMATH_SVERIF_CALLS, 'utf8').trimEnd().split('\n')) {
  if (line.startsWith('END ')) { assert.equal(count, Number(line.slice(4))); continue; }
  const [tag, type, fn, at, args, expected, status, field] = line.split('\t');
  assert.equal(tag, 'R');
  let values = [], code = 0, input = '-';
  try {
    const out = m[type].call(m.functionNames[Number(fn)], args.split(',').map(number));
    values = typeof out === 'number' ? [out] : Object.values(out);
  } catch (e) {
    if (!(e instanceof HtHxError)) throw e;
    code = e.status; input = e.input || '-';
  }
  assert.deepEqual([code, input, values.map(bits).join(',') || '-'], [Number(status), field, expected], at);
  count += 1;
}
console.log(`wasm cross-surface: ${count} calls, exact status, field and bits`);
