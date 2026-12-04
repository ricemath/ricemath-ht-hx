import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { HtHxError, load, STATUS } from "../../wasm/js/ht-hx.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("engine requires initialization", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});

const wasmPath = process.env.RICEMATH_HT_HX_WASM;
assert.ok(wasmPath, "RICEMATH_HT_HX_WASM must name the wasm module");
const module = await load(await readFile(wasmPath));
setEngine(module);

await test("four Excel functions equal f64 members bit for bit at edges and interior", (): void => {
  const pairs = [
    [
      functions.crossflow_cmax_mixed_effectiveness,
      module.f64.crossflowCmaxMixedEffectiveness.bind(module.f64),
    ],
    [
      functions.crossflow_cmin_mixed_effectiveness,
      module.f64.crossflowCminMixedEffectiveness.bind(module.f64),
    ],
    [
      functions.crossflow_both_mixed_effectiveness,
      module.f64.crossflowBothMixedEffectiveness.bind(module.f64),
    ],
    [functions.crossflow_cmax_mixed_ntu, module.f64.crossflowCmaxMixedNtu.bind(module.f64)],
  ] as const;
  for (const [excel, wrapper] of pairs) {
    for (const input of [0, 1e-8, 0.25, 0.5]) {
      for (const cr of [0, 0.5, 1]) {
        assert.ok(Object.is(excel(input, cr), wrapper(input, cr)));
      }
    }
  }
});

await test("invalid inputs map to NUM and identify the argument", (): void => {
  assert.throws((): number => functions.crossflow_cmax_mixed_effectiveness(-1, 0.5), /#NUM!.*ntu/);
  assert.throws((): number => functions.crossflow_cmin_mixed_effectiveness(1, NaN), /#NUM!.*cr/);
  assert.throws((): number => functions.crossflow_cmax_mixed_ntu(2, 0.5), /#NUM!.*effectiveness/);
  assert.throws((): number => functions.crossflow_cmax_mixed_ntu(1, 0), /#NUM!/);
});

await test("error factory receives mapped codes and ordinary exceptions pass through", (): void => {
  setErrorFactory((code, message): Error => new TypeError(`${code}: ${message}`));
  for (const status of [
    STATUS.INVALID_INPUT,
    257,
    513,
    STATUS.NO_VALUE,
    STATUS.NO_CONVERGENCE,
    STATUS.BAD_CALL,
  ]) {
    const expected =
      status === STATUS.NO_CONVERGENCE || status === STATUS.BAD_CALL ? "#VALUE!" : "#NUM!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new HtHxError(status, "test", "ntu", "reason");
        }),
      { name: "TypeError", message: `${expected}: ntu: reason` },
    );
  }
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
});
