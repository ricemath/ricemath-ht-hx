// The f32 and ratio forms: one call per form with the example of docs/number-forms.tsv, and the edge cases.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import { HtHxError, load } from '../js/ht-hx.js';
import { F32_FORMS, RATIO_FORMS } from '../js/number-forms.js';

const read = (p) => readFileSync(new URL(p, import.meta.url), 'utf8');
const m = await load(readFileSync(process.argv[2] ?? 'target/wasm/ht-hx.wasm'));
const [head, ...lines] = read('../../docs/number-forms.tsv').trimEnd().split('\n').map((l) => l.split('\t'));
const rows = lines.map((l) => Object.fromEntries(head.map((h, i) => [h, l[i] ?? ''])));
const table = [...read('../js/ht-hx.js').matchAll(/\['(\w+)', '(\w+)', '([\w ]*)', '[\w ]*'\]/g)];
const member = Object.fromEntries(table.map((t) => [t[2], t[1]]));
const ARRANGEMENT = { Counterflow: 0, ParallelFlow: 1 };
const readme = read('../js/README.md');
const section = readme.split('## Number types')[1].split('\n## ')[0];

/** The numbers of an example of the list: `Arrangement::Counterflow, 0.5_f64, 1.0, 2`. */
const example = (text) => text.split(',').flatMap((t) => {
  const a = t.trim().match(/^Arrangement::(\w+)$/);
  // The module takes the arrangement code and the shell passes; the passes do not matter for these two.
  return a ? [ARRANGEMENT[a[1]], 1] : [Number(t.trim().replace(/_f64$/, ''))];
});
const WHOLE = new Set(['arrangement', 'shell_passes', 'units']);
/** A decimal number as an exact ratio of bigints. */
const exact = (x) => {
  const [int, frac = ''] = String(x).split('.');
  return { num: BigInt(int + frac), den: 10n ** BigInt(frac.length) };
};
const names = Object.fromEntries(table.map((t) => [t[2], t[3].split(' ')]));
const forRows = (fn) => rows.filter((r) => member[r.function]).forEach(fn);
const same = (a, b) => assert.deepEqual(a, b);

// Given a form in docs/number-forms.tsv, when the coverage test runs, then this language has it or its page says why not.
test('each form of the list is there or the page says why not', () => {
  forRows((r) => {
    const name = member[r.function];
    assert.equal(typeof m.f64[`${name}F32`], r.f32 === 'native' ? 'function' : 'undefined', `${name}F32`);
    const ratio = r.ratio === 'rounded' || r.ratio === 'exact';
    assert.equal(typeof m.f64[`${name}Ratio`], ratio ? 'function' : 'undefined', `${name}Ratio`);
    if (!ratio) assert.ok(section.includes(name), `${name} is named on the page`);
  });
  for (const r of rows.filter((x) => !member[x.function])) {
    assert.match(r.module, /^batch/, r.function);
    assert.ok(section.includes(r.function), `${r.function} is named on the page`);
  }
  assert.equal(F32_FORMS.length, rows.filter((r) => member[r.function] && r.f32 === 'native').length);
  assert.equal(RATIO_FORMS.length, rows.filter((r) => member[r.function] && /^(rounded|exact)$/.test(r.ratio)).length);
  assert.deepEqual(Object.keys(m.f32).sort(), Object.keys(m.f64).sort());
});

// Given the example of each f32 form, when it is called, then the result is the f32 result of the plain function.
test('each f32 form gives the single-precision result of the plain function', () => {
  forRows((r) => {
    if (r.f32 !== 'native') return;
    const name = member[r.function];
    const args = example(r.example);
    const want = m.f32[name](...args);
    const got = m.f64[`${name}F32`](...args);
    const round = (v) => (typeof v === 'number' ? Math.fround(v) : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, Math.fround(x)])));
    same(got, round(want));
    same(m.f32[`${name}F32`](...args), round(want));
  });
});

// Given the example of each ratio form as bigint and as ratio parts, when it is called, then the result is the plain or the exact result.
test('each ratio form gives the plain result or the exact ratio', () => {
  forRows((r) => {
    if (r.ratio !== 'rounded' && r.ratio !== 'exact') return;
    const name = member[r.function];
    const args = example(r.example);
    const fn = names[r.function];
    const asRatio = args.map((x, i) => (WHOLE.has(fn[i]) ? x : exact(x)));
    const mixed = args.map((x, i) => (WHOLE.has(fn[i]) ? x : Number.isInteger(x) && i % 2 === 0 ? BigInt(x) : exact(x)));
    const plain = m.f64[name](...args);
    for (const given of [asRatio, mixed]) {
      const got = m.f64[`${name}Ratio`](...given);
      if (r.ratio === 'exact') {
        same(got, { num: BigInt(r.formula), den: 1n });
        assert.equal(Number(got.num) / Number(got.den), plain);
      } else same(got, plain);
    }
  });
});

// Given the integer 2^53 + 1, when a function with a rounded ratio form gets it, then the result is an error.
test('2^53 + 1 is an error, 2^53 is exact, a denominator of 0 and a value above f32 are errors', () => {
  const fail = (f, code) => assert.throws(f, (e) => e instanceof HtHxError && (code === undefined || e.status === code));
  fail(() => m.f64.counterflowEffectivenessRatio(2n ** 53n + 1n, 1n), 257);
  same(m.f64.counterflowEffectivenessRatio(2n ** 53n, 1n), m.f64.counterflowEffectiveness(2 ** 53, 1));
  fail(() => m.f64.counterflowEffectivenessRatio(1n, { num: 1n, den: 0n }), 513);
  fail(() => m.f64.counterflowEffectivenessRatio(2n ** 63n, 1n), 1);
  fail(() => m.f64.counterflowEffectivenessRatio(-(2n ** 63n) - 1n, 1n), 1);
  fail(() => m.f64.counterflowEffectivenessRatio(1, 1n), 1);
  fail(() => m.f64.counterflowEffectivenessRatio(1n), 100);
  fail(() => m.f64.shellFCorrectionFactorRatio({ num: 1n, den: 0n }, 1n), 257);
  fail(() => m.f64.counterflowEffectivenessF32(1e300, 0.5), 257);
  fail(() => m.f64.counterflowEffectivenessF32(3.5e38, 0.5), 257);
  fail(() => m.f64.shellTubeEffectivenessRatio(2n, 1n, -1), 100);
});
