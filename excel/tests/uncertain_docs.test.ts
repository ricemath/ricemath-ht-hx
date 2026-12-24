import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/ht-hx.js";
import { setEngine } from "../src/engine.ts";
import * as uncertain from "../src/functions_u.ts";

const wasmPath = process.env.RICEMATH_HT_HX_WASM;
assert.ok(wasmPath, "RICEMATH_HT_HX_WASM must name the wasm module");
setEngine(await load(readFileSync(wasmPath)));
const document = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");

function digits(row: unknown[] | undefined): string[] {
  assert.ok(row);
  return row.slice(0, 2).map((cell): string => (cell as number).toPrecision(12));
}

await test("Given docs/excel.md, when the _U example runs, then its numbers are the results", (): void => {
  const [value, std] = digits(uncertain.counterflow_effectiveness_u(2, 0.5, 0.1, 0.02)[0]);
  assert.ok(document.includes(`${String(value)} \\| ${String(std)} \\| (empty)`));
  const near = uncertain.counterflow_effectiveness_u(2, 0.99, 0.1, 0.02)[0];
  assert.ok(near);
  assert.ok(document.includes(`gives ${digits(near).join(", ")} and \`near_limit: cr\``));
  assert.ok(document.includes("existing formulas do not change"));
});
