// Uncertain calls of the JavaScript wrapper: `{ value, stdDev }` arguments under the plain function names.
// Run: node --test wasm/tests/uncertain.mjs (needs target/wasm/ht-hx.wasm from the gate).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { before, test } from 'node:test';
import * as w from '../js/ht-hx.js';

const bytes = readFileSync(process.argv.find((a) => a.endsWith('.wasm')) ?? 'target/wasm/ht-hx.wasm');
const tsv = readFileSync(new URL('../../tests/data/uncertain_reference.tsv', import.meta.url), 'utf8');
const camel = (s) => s.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const rec = (value, stdDev = 0) => ({ value, stdDev });
const ARRANGEMENT = { counterflow: [0, 0], shell2: [2, 2], crossflow_unmixed: [3, 0] };
const rss = (g, s) => Math.sqrt(g.reduce((t, x, i) => t + (x * s[i]) ** 2, 0));

let f;
const warned = [];
before(async () => {
  f = (await w.load(bytes)).f64;
});
const quiet = (run) => {
  const keep = console.warn;
  warned.length = 0;
  console.warn = (...a) => warned.push(a.join(' '));
  try {
    return run();
  } finally {
    console.warn = keep;
  }
};

/** Splits a reference row into the call: member, plain arguments, whole-number mask, output field, gradient. */
function row(line) {
  const c = line.split('\t');
  if (!c[0].startsWith('p3:')) {
    // A one-input row has an empty second column: name, x, '', gradient.
    if (c[2] === '') return { member: camel(c[0]), args: [Number(c[1])], whole: [], field: null, grad: [Number(c[3])] };
    return { member: camel(c[0]), args: c.slice(1, 3).map(Number), whole: [], field: null, grad: c.slice(3, 5).map(Number) };
  }
  const [, name, variant, field] = c[0].split(':');
  let args = c[1].split(',').map(Number);
  let whole = [];
  if (variant in ARRANGEMENT) {
    args = [...ARRANGEMENT[variant], ...args];
    whole = [0, 1];
  } else if (variant !== '-') {
    args = [...args, Number(variant)];
    whole = [args.length - 1];
  }
  return { member: camel(name), args, whole, field: field === '-' ? null : field, grad: c.slice(2).join(',').split(',').filter(Boolean).map(Number) };
}
const rows = () => tsv.split('\n').filter(Boolean).map(row);
const reals = (r) => r.args.map((a, i) => i).filter((i) => !r.whole.includes(i));
const pick = (res, field) => (field ? res[field] : res);

// Given plain numbers, when each function runs, then the result and the errors are as before.
test('plain calls return the same type and bits, and the same error message', () => {
  assert.equal(f.counterflowEffectiveness(2, 0.5), 0.7746003264394359);
  assert.deepEqual({ ...f.crossflowBothMixedPeak(0.5) }, { ntu: 4.1027648485384, effectiveness: 0.74248552406383 });
  assert.throws(() => f.counterflowNtu(0.5, 1.5), (e) => e instanceof w.HtHxError && e.code === 'invalid_input' && /at cr/.test(e.message));
  assert.throws(() => f.counterflowNtu(0.5), (e) => e.status === w.STATUS.BAD_CALL);
});

// Given a record mixed with plain numbers, when the function runs, then the value has the plain bits.
test('a mixed call returns value, stdDev and gradient with the plain value bits', () => {
  const plain = f.counterflowEffectiveness(2, 0.5);
  const r = f.counterflowEffectiveness(rec(2, 0.01), 0.5);
  assert.ok(Object.is(r.value, plain));
  assert.equal(r.gradient.length, 2);
  assert.ok(Math.abs(r.stdDev - rss(r.gradient, [0.01, 0])) < 1e-15);
  assert.deepEqual(r.warnings, []);
  // Every in-scope function: all arguments uncertain gives the plain value bits.
  for (const r0 of rows()) {
    const plainRes = f[r0.member](...r0.args);
    const args = r0.args.map((a, i) => (r0.whole.includes(i) ? a : rec(a, 1e-4 * Math.abs(a))));
    const got = quiet(() => f[r0.member](...args));
    assert.ok(Object.is(pick(got, r0.field).value, pick(plainRes, r0.field)), `${r0.member} ${r0.field}`);
  }
});

// Given tests/data/uncertain_reference.tsv, when the uncertain calls run, then the gradient agrees.
test('gradients agree with the reference file, for exact inputs and for one uncertain input', () => {
  let count = 0;
  for (const r0 of rows()) {
    const idx = reals(r0);
    for (const first of [false, true]) {
      const args = r0.args.map((a, i) => (r0.whole.includes(i) ? a : rec(a, first && i === idx[0] ? 1e-6 : 0)));
      const got = pick(quiet(() => f[r0.member](...args)), r0.field);
      assert.equal(got.gradient.length, r0.grad.length, r0.member);
      got.gradient.forEach((g, k) => {
        const want = r0.grad[k];
        assert.ok(Math.abs(g - want) <= 1e-9 * Math.max(Math.abs(want), 1e-300) + 1e-13, `${r0.member} ${r0.field} grad ${k}: ${g} vs ${want}`);
      });
      if (!first) assert.equal(got.stdDev, 0);
    }
    count += 1;
  }
  assert.ok(count > 100, `${count} rows`);
});

// Given an input within 2 standard deviations of its limit, then the warning names it and console.warn is called.
test('near_limit is in the warnings array and console.warn is called', () => {
  const r = quiet(() => f.counterflowNtu(rec(0.5, 0.01), rec(0.95, 0.03)));
  assert.ok(Number.isFinite(r.value) && Number.isFinite(r.stdDev));
  assert.deepEqual(r.warnings.map((x) => ({ ...x })), [{ kind: 'near_limit', input: 'cr' }]);
  assert.equal(warned.length, 1);
  assert.match(warned[0], /near_limit.*cr/);
  const far = quiet(() => f.counterflowNtu(rec(0.5, 0.01), rec(0.5, 0.01)));
  assert.deepEqual(far.warnings, []);
  assert.equal(warned.length, 0);
});

// Given a seam, then a corner gives std_dev = u + s with the near_limit warning; a jump leaves the output null.
test('a corner seam keeps the result and warns; a jump with no output left throws', () => {
  const r = quiet(() => f.counterflowEffectiveness(rec(2, 0.01), rec(1, 0.01)));
  assert.ok(Number.isFinite(r.stdDev));
  assert.ok(Math.abs(r.stdDev - rss(r.gradient, [0.01, 0.01])) < 1e-12 * r.stdDev, 'std_dev follows the scaled gradient');
  assert.deepEqual(r.warnings.map((x) => x.kind), ['near_limit']);
  assert.equal(warned.length, 1);
  assert.throws(() => f.seriesCounterflowUnitEffectiveness(rec(1, 0.01), 0.5, 2), (e) => e.status === w.STATUS.NO_VALUE);
  const two = quiet(() => f.crossflowBothMixedPeak(rec(0.5, 0.01)));
  assert.deepEqual({ ...two.unavailable }, {});
});

// Given a library Uncertain object, or a bad std_dev, when the function runs, then an error names the reason.
test('an Uncertain object and a bad stdDev throw', () => {
  class Uncertain {
    constructor() {
      this.value = 0.5;
      this.std_dev = 0.01;
    }
  }
  assert.throws(() => f.counterflowNtu(new Uncertain(), 0.5), (e) => e.status === w.STATUS.BAD_CALL && /Uncertain object/.test(e.message));
  for (const bad of [-0.1, Infinity, NaN]) {
    assert.throws(() => f.counterflowNtu(rec(0.5, bad), 0.5), (e) => e.code === 'invalid_input' && e.input === 'std_dev' && /std_dev/.test(e.message));
  }
  assert.throws(() => f.counterflowNtu({ value: 0.5 }, 0.5), /stdDev/);
  assert.throws(() => f.rate(rec(0), 0, 100, 20, 2, 3, 4), (e) => e.status === w.STATUS.BAD_CALL);
});

// Given a correlation matrix, then the variance sum has the cross term.
test('a correlation matrix gives the full variance sum', () => {
  const a = f.counterflowNtu(rec(0.5, 0.01), rec(0.5, 0.01));
  const b = f.counterflowNtu(rec(0.5, 0.01), rec(0.5, 0.01), { correlation: [[1, 1], [1, 1]] });
  const [g0, g1] = a.gradient;
  assert.ok(Math.abs(a.stdDev ** 2 - (g0 ** 2 + g1 ** 2) * 1e-4) < 1e-15);
  assert.ok(Math.abs(b.stdDev - Math.abs(g0 + g1) * 0.01) < 1e-15);
  assert.throws(() => f.counterflowNtu(rec(0.5, 0.01), 0.5, { correlation: [[1]] }), (e) => e.input === 'correlation');
});

// Given the f32 precision, then a record call works there too.
test('f32 accepts records', async () => {
  const g = (await w.load(bytes)).f32;
  const r = g.counterflowEffectiveness(rec(2, 0.01), 0.5);
  assert.ok(Object.is(r.value, g.counterflowEffectiveness(2, 0.5)));
});
