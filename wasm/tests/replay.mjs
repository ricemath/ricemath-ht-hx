// Replay native results through the wrapper, retaining all IEEE 754 bits, including NaNs.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { HtHxError, STATUS, load } from '../js/ht-hx.js';

const module = await WebAssembly.compile(readFileSync(process.argv[2] ?? 'target/wasm/ht-hx.wasm'));
assert.deepEqual(WebAssembly.Module.imports(module), [], 'module must have no imports');
const m = await load(module);
const view = new DataView(new ArrayBuffer(8));
const bits = (x) => { view.setFloat64(0, x); return view.getBigUint64(0).toString(16).padStart(16, '0'); };
const number = (s) => { assert.match(s, /^[0-9a-f]{16}$/); view.setBigUint64(0, BigInt(`0x${s}`)); return view.getFloat64(0); };
const values = (x) => typeof x === 'number' ? [x] : Object.values(x);
let count = 0, end, differences = 0;
const seen = new Set();
const seenStatus = new Set();
const difference = (at, error) => {
  if (differences < 20) console.error(`${at}: ${error.message}`);
  differences += 1;
};
for (const line of readFileSync(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8').trimEnd().split('\n')) {
  if (line.startsWith('END ')) {
    assert.equal(end, undefined, 'duplicate END');
    assert.match(line, /^END \d+$/);
    end = Number(line.slice(4));
    continue;
  }
  assert.equal(end, undefined, 'row after END');
  const [tag, type, fn, at, args, expected, status, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R');
  assert.equal(extra.length, 0);
  assert.ok(type === 'f64' || type === 'f32');
  assert.match(fn, /^\d+$/);
  assert.ok(Number(fn) < m.functionNames.length);
  seen.add(`${type}:${fn}`);
  count += 1;
  try {
    let got = [], code = 0, input = '-';
    try { got = values(m[type].call(m.functionNames[Number(fn)], args.split(',').map(number))).map(bits); }
    catch (e) {
      if (!(e instanceof HtHxError)) throw e;
      code = e.status;
      input = e.input || '-';
    }
    seenStatus.add(code % 256);
    assert.equal(code, Number(status), 'status');
    assert.equal(input, field, 'detail field');
    assert.equal(got.join(',') || '-', expected, 'result bits');
  } catch (e) { difference(at, e); }
}
assert.equal(count, end, 'row count must equal END');
for (const type of ['f64', 'f32']) {
  for (let fn = 0; fn < m.functionNames.length; fn += 1) assert.ok(seen.has(`${type}:${fn}`), `missing ${type} function ${fn}`);
  for (const [member, name, args] of [
    ['counterflowEffectiveness', 'counterflow_effectiveness', [2, 0.5]],
    ['crossflowBothMixedPeak', 'crossflow_both_mixed_peak', [0.5]],
    ['rate', 'rate', [0, 0, 100, 20, 2, 4, 3]],
    // The 11 functions that the fixture file does not hold: each member against its numbered call.
    ['correctionFactor', 'correction_factor', [1, 0, 0.5, 0.5]],
    ['counterflowTemperaturesAt', 'counterflow_temperatures_at', [100, 20, 2, 3, 4, 0.5]],
    ['crossflowBothMixedNtu', 'crossflow_both_mixed_ntu', [0.5, 0.5]],
    ['crossflowUnmixedEffectivenessApprox', 'crossflow_unmixed_effectiveness_approx', [2, 0.5]],
    ['ntu', 'ntu', [0, 0, 0.5, 0.5]],
    ['parallelFlowTemperaturesAt', 'parallel_flow_temperatures_at', [100, 20, 2, 3, 4, 0.5]],
    ['seriesCounterflowEffectiveness', 'series_counterflow_effectiveness', [0.5, 0.5, 2]],
    ['seriesCounterflowUnitEffectiveness', 'series_counterflow_unit_effectiveness', [0.5, 0.5, 2]],
    ['seriesParallelEffectiveness', 'series_parallel_effectiveness', [0.5, 0.5, 2]],
    ['seriesParallelUnitEffectiveness', 'series_parallel_unit_effectiveness', [0.5, 0.5, 2]],
    ['sizeUa', 'size_ua', [0, 0, 100, 20, 2, 3, 40]],
  ]) {
    const got = values(m[type][member](...args));
    assert.ok(got.every(Number.isFinite), `${type} ${name}: finite result`);
    assert.deepEqual(got.map(bits), values(m[type].call(name, args)).map(bits));
  }
}
// D5.7: the module reports 37 functions through rm_hx_wasm_function_count.
assert.equal(m.exports.rm_hx_wasm_function_count(), 37, 'function_count');
assert.equal(m.functionNames.length, 37);
// The status table is the C table; the module has no pointer argument and catches no panic,
// so NULL_POINTER and PANIC must not occur in any replayed row.
assert.deepEqual([STATUS.NULL_POINTER, STATUS.PANIC, STATUS.UNKNOWN_ERROR], [4, 5, 6]);
assert.ok(!seenStatus.has(STATUS.NULL_POINTER) && !seenStatus.has(STATUS.PANIC), 'no null_pointer or panic status');
assert.equal(differences, 0, `${differences} fixture differences`);
console.log(`wasm replay: ${count} fixture rows with equal bits`);
