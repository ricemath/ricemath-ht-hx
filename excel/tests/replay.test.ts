import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/ht-hx.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, fixture, numbers, results } from "./lib/fixtures.ts";

const resultPath = process.env.RICEMATH_HT_HX_RESULTS;
assert.ok(resultPath, "RICEMATH_HT_HX_RESULTS must name native fixture results");
const wasmPath = process.env.RICEMATH_HT_HX_WASM;
assert.ok(wasmPath, "RICEMATH_HT_HX_WASM must name the wasm module");
const module = await load(readFileSync(wasmPath));
setEngine(module);
const bound: Record<string, (...args: number[]) => number | number[][]> = functions;

// The f32 and ratio forms of the wasm package (`nameF32`, `nameRatio`) have no custom function: a cell holds one
// number type, and the forms for f32 and for exact ratios come with the own task of this language. Each such member
// must still belong to a plain member that has a custom function.
const FORM = /(F32|Ratio)$/;

function requireBindings(bindings: typeof bound): void {
  const members = Object.keys(module.f64).filter((name) => name !== "call");
  for (const member of members.filter((name) => FORM.test(name))) {
    assert.ok(members.includes(member.replace(FORM, "")), `form without a plain member: ${member}`);
  }
  for (const member of members.filter((name) => !FORM.test(name))) {
    const name = member.replace(/[A-Z]/g, (letter) => `_${letter.toLowerCase()}`);
    assert.equal(typeof bindings[name], "function", `missing custom function: ${member}`);
  }
}

await test("Given wrapper members, when exports load, then each has one custom function", (): void => {
  requireBindings(bound);
  assert.deepEqual(Object.keys(bound).sort(), [...module.functionNames].sort());
  const source = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
  const ids = [...source.matchAll(/@customfunction (\w+)/g)].map((match) => match[1]);
  assert.deepEqual(ids.sort(), module.functionNames.map((name) => name.toUpperCase()).sort());
});

await test("Given a missing custom function, when coverage runs, then it names the member", (): void => {
  for (const name of module.functionNames) {
    const missing = Object.fromEntries(Object.entries(bound).filter(([key]) => key !== name));
    const member = name.replace(/_([a-z])/g, (_, letter: string) => letter.toUpperCase());
    assert.throws(
      (): void => {
        requireBindings(missing);
      },
      new RegExp(`missing custom function: ${member}\\b`),
    );
  }
});

await test("Given native rows, when replayed through Excel, then bits and mapped errors match", (): void => {
  assert.deepEqual(numbers("-"), []);
  const cache = new Map<string, string[]>();
  const covered = new Set<string>();
  let replayed = 0;
  for (const row of results(resultPath)) {
    if (row[1] !== "f64") continue;
    const [, , id, at, input, output, status, field] = row;
    assert.ok(id && at && input && output && status && field);
    const name = module.functionNames[Number(id)];
    assert.ok(name, at);
    const source = fixture(at, cache);
    assert.equal(source.function, name, at);
    const fn = bound[name];
    assert.ok(fn, `missing custom function: ${name}`);
    const args = numbers(input);
    if (Number(status) === 0) {
      assert.equal(source.error ?? "-", "-", at); // The shell files hold values only.
      const value = fn(...args);
      const values = typeof value === "number" ? [value] : value[0];
      assert.ok(values, at);
      assert.deepEqual(values.map(bits), output.split(","), at);
      if (typeof value !== "number") assert.equal(value.length, 1, at);
    } else {
      const kind = Number(status) & 255;
      const code = kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!";
      assert.notEqual(source.error, "-", at);
      assert.throws(
        (): unknown => fn(...args),
        (error: unknown): boolean => {
          assert.ok(error instanceof Error, at);
          assert.ok(error.message.startsWith(`${code}:`), at);
          if (field !== "-") assert.ok(error.message.includes(`${field}:`), at);
          return true;
        },
        at,
      );
    }
    covered.add(name);
    replayed += 1;
  }
  assert.deepEqual([...covered].sort(), Object.keys(functions).sort());
  console.log(`Excel replay: ${String(replayed)} f64 rows; all wrapper members covered`);
});

await test("Given invalid integer or enum inputs, when called, then Excel rejects them", (): void => {
  for (const shell_passes of [NaN, Infinity, -1, 0.5, 4294967296]) {
    assert.throws((): number => functions.shell_tube_max_p(1, shell_passes), /#VALUE!/);
    assert.throws(
      (): number => functions.shell_tube_correction_factor(0.1, 1, shell_passes),
      /#VALUE!/,
    );
  }
  assert.throws((): number => functions.shell_tube_max_p(1, 0), /#NUM!.*shell_passes/);
  for (const arrangement of [NaN, Infinity, -1, 0.5, 7]) {
    const error = arrangement === 7 ? /#NUM!.*arrangement/ : /#VALUE!/;
    assert.throws((): number => functions.correction_factor(arrangement, 0, 0.1, 1), error);
    assert.throws(
      (): number => functions.mean_temperature_difference(arrangement, 0, 100, 80, 20, 40),
      error,
    );
  }
});
