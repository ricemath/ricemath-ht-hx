import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/ht-hx.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_HT_HX_WASM;
assert.ok(wasmPath, "RICEMATH_HT_HX_WASM must name the wasm module");
const module = await load(readFileSync(wasmPath));
setEngine(module);
const bound: Record<string, (...args: number[]) => number | number[][]> = functions;
const cases: [string, string, number[][]][] = [
  [
    "ua_from_temperatures",
    "uaFromTemperatures",
    [
      [0, 0, 100, 80, 20, 40, 120],
      [2, 2, 100, 80, 20, 40, 0],
    ],
  ],
  [
    "shell_tube_effectiveness",
    "shellTubeEffectiveness",
    [
      [0, 0, 1],
      [2, 1, 2],
    ],
  ],
  [
    "shell_tube_ntu",
    "shellTubeNtu",
    [
      [0, 0, 1],
      [0.4, 1, 2],
    ],
  ],
  [
    "series_counterflow_effectiveness",
    "seriesCounterflowEffectiveness",
    [
      [0, 0, 1],
      [1, 1, 2],
    ],
  ],
  [
    "series_counterflow_unit_effectiveness",
    "seriesCounterflowUnitEffectiveness",
    [
      [0, 0, 1],
      [1, 1, 2],
    ],
  ],
  [
    "series_parallel_effectiveness",
    "seriesParallelEffectiveness",
    [
      [0, 0, 1],
      [0.2, 0.5, 2],
    ],
  ],
  [
    "series_parallel_unit_effectiveness",
    "seriesParallelUnitEffectiveness",
    [
      [0, 0, 1],
      [0.2, 0.5, 2],
    ],
  ],
  [
    "counterflow_effectiveness",
    "counterflowEffectiveness",
    [
      [0, 0],
      [2, 1],
    ],
  ],
  [
    "parallel_flow_effectiveness",
    "parallelFlowEffectiveness",
    [
      [0, 0],
      [2, 1],
    ],
  ],
  ["phase_change_effectiveness", "phaseChangeEffectiveness", [[0], [2]]],
  [
    "counterflow_temperatures_at",
    "counterflowTemperaturesAt",
    [
      [100, 20, 1, 1, 0, 0],
      [100, 20, 2, 3, 4, 1],
    ],
  ],
  [
    "parallel_flow_temperatures_at",
    "parallelFlowTemperaturesAt",
    [
      [100, 20, 1, 1, 0, 0],
      [100, 20, 2, 3, 4, 1],
    ],
  ],
  [
    "effectiveness",
    "effectiveness",
    [
      [0, 0, 0, 0],
      [2, 2, 2, 1],
    ],
  ],
  [
    "rate",
    "rate",
    [
      [0, 0, 100, 20, 1, 1, 0],
      [2, 2, 100, 20, 2, 3, 4],
    ],
  ],
  [
    "ntu",
    "ntu",
    [
      [0, 0, 0, 0],
      [2, 2, 0.4, 1],
    ],
  ],
  [
    "size_ua",
    "sizeUa",
    [
      [0, 0, 100, 100, 1, 1, 0],
      [2, 2, 100, 20, 2, 3, 40],
    ],
  ],
];

for (const [name, member, inputs] of cases) {
  await test(`Given ${name}, when called at two valid inputs, then wrapper bits match`, (): void => {
    const fn = bound[name];
    assert.ok(fn, `missing custom function: ${member}`);
    for (const args of inputs) {
      const expected = module.f64.call(name, args);
      const actual = fn(...args);
      const row = typeof actual === "number" ? [actual] : actual[0];
      assert.ok(row);
      const values = typeof expected === "number" ? [expected] : Object.values(expected);
      assert.deepEqual(row.map(bits), values.map(bits));
      if (typeof actual !== "number") assert.equal(actual.length, 1);
    }
  });
}

await test("Given invalid module inputs, when called, then Excel errors identify fields", (): void => {
  for (const [name, args, field] of [
    ["ua_from_temperatures", [0, 0, 100, 80, 20, 40, -1], "duty"],
    ["shell_tube_effectiveness", [1, 0.5, 0], "shell_passes"],
    ["counterflow_temperatures_at", [100, 20, 2, 3, 4, 2], "z"],
    ["rate", [0, 0, 100, 20, 0, 3, 4], "c_hot"],
  ] as const) {
    const fn = bound[name];
    assert.ok(fn, name);
    assert.throws(() => fn(...args), new RegExp(`#NUM!.*${field}`));
  }
});
