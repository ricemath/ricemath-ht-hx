import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/ht-hx.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import * as uncertain from "../src/functions_u.ts";
import { bits } from "./lib/fixtures.ts";

const wasmPath = process.env.RICEMATH_HT_HX_WASM;
assert.ok(wasmPath, "RICEMATH_HT_HX_WASM must name the wasm module");
setEngine(await load(readFileSync(wasmPath)));
const plain: Record<string, (...args: number[]) => number | number[][]> = functions;
const withSd: Record<string, (...args: number[]) => unknown[][]> = uncertain;
const table = readFileSync(new URL("../../tests/data/uncertain_reference.tsv", import.meta.url), "utf8");

// Whole-number arguments of the arrangement names that the table uses.
const arrangements: Record<string, number[]> = {
  counterflow: [0, 0],
  crossflow_unmixed: [3, 0],
  shell2: [2, 2],
};
const outputs: Record<string, string[]> = {
  rate: ["duty", "t_hot_out", "t_cold_out"],
  counterflow_temperatures_at: ["hot", "cold"],
  parallel_flow_temperatures_at: ["hot", "cold"],
};

interface Case {
  name: string;
  whole: number[];
  x: number[];
  gradient: number[];
  output: number;
}

function cases(): Case[] {
  const found: Case[] = [];
  for (const line of table.split("\n").filter((l) => l.length > 0)) {
    const f = line.split("\t");
    const key = (f[0] ?? "").split(":");
    if (key[0] !== "p3") {
      const name = key[0] ?? "";
      const x = name === "phase_change_ntu" ? [Number(f[1])] : [Number(f[1]), Number(f[2])];
      const g = name === "phase_change_ntu" ? [Number(f[3])] : [Number(f[3]), Number(f[4])];
      found.push({ name, whole: [], x, gradient: g, output: 0 });
      continue;
    }
    const name = key[1] ?? "";
    const x = (f[1] ?? "").split(",").map(Number);
    const gradient = (f[2] ?? "").split(",").map(Number);
    if (name === "rate" || name === "size_ua") {
      const whole = arrangements[key[2] ?? ""];
      assert.ok(whole, `arrangement ${key[2] ?? ""}`);
      found.push({ name, whole, x, gradient, output: outputs[name]?.indexOf(key[3] ?? "") ?? 0 });
    } else if (name.endsWith("_temperatures_at")) {
      found.push({ name, whole: [], x, gradient, output: key[3] === "cold" ? 1 : 0 });
    } else if (/^(shell_tube|series)/.test(name)) {
      found.push({ name, whole: [Number(key[2])], x, gradient, output: 0 });
    } else found.push({ name, whole: [], x, gradient, output: 0 });
  }
  return found;
}

await test("Given the reference table, when the _U functions run, then value and std_dev agree with it", (): void => {
  let checked = 0;
  for (const c of cases()) {
    const fn = withSd[`${c.name}_u`];
    assert.ok(fn, `missing ${c.name}_u`);
    const sd = c.x.map((v) => 1e-4 * Math.max(Math.abs(v), 1));
    // The whole numbers come first for the arrangement functions and last for the shell and series ones.
    const wholeLast = /^(shell_tube|series)/.test(c.name);
    const args = (whole: number[], tail: number[]): number[] =>
      wholeLast ? [...c.x, ...whole, ...tail] : [...whole, ...c.x, ...tail];
    const rows = fn(...args(c.whole, sd));
    const row = rows[c.output];
    assert.ok(row, `${c.name}: row ${String(c.output)}`);
    const [value, std] = row;
    assert.equal(typeof value, "number", `${c.name}: ${String(row[2])}`);
    const expected = c.gradient.reduce((sum, g, i) => sum + (g * (sd[i] ?? 0)) ** 2, 0) ** 0.5;
    assert.ok(
      Math.abs((std as number) - expected) <= 1e-8 * Math.max(expected, 1e-300),
      `${c.name} at ${c.x.join(",")}: std_dev ${String(std)}, want ${String(expected)}`,
    );
    const base = plain[c.name];
    assert.ok(base);
    const result = base(...args(c.whole, []));
    const first = typeof result === "number" ? result : (result[0] ?? [])[c.output];
    assert.equal(bits(value as number), bits(first as number), `${c.name}: value bits`);
    checked += 1;
  }
  assert.ok(checked >= 120, `${String(checked)} rows`);
});

await test("Given exact inputs, when a _U function runs, then std_dev is 0 and an empty std_dev cell counts as 0", (): void => {
  const exact = withSd["counterflow_effectiveness_u"];
  assert.ok(exact);
  assert.deepEqual(exact(2, 0.5, 0, 0), [[plain["counterflow_effectiveness"]?.(2, 0.5), 0, ""]]);
  // Excel passes an empty cell as null.
  assert.deepEqual(
    exact(2, 0.5, null as unknown as number, null as unknown as number)[0]?.[1],
    0,
  );
});

await test("Given an input near its limit, when a _U function runs, then the result is full and the note names the input", (): void => {
  const fn = withSd["counterflow_effectiveness_u"];
  assert.ok(fn);
  const row = fn(2, 0.99, 0, 0.02)[0];
  assert.ok(row);
  assert.equal(typeof row[0], "number");
  assert.match(String(row[2]), /^near_limit: cr$/);
});

await test("Given a bad std_dev or an input outside its range, when a _U function runs, then it is refused with the input named", (): void => {
  const fn = withSd["counterflow_effectiveness_u"];
  assert.ok(fn);
  assert.throws(() => fn(2, 0.5, -1, 0), /#NUM!.*std_dev/);
  assert.throws(() => fn(2, 0.5, Number.NaN, 0), /#NUM!.*std_dev/);
  assert.throws(() => fn(2, 0.5, Number.POSITIVE_INFINITY, 0), /#NUM!.*std_dev/);
  assert.throws(() => fn(-1, 0.5, 0, 0), /#NUM!.*ntu/);
});

await test("Given a function with two outputs, when a _U function runs, then each output has a row of three cells", (): void => {
  const peak = withSd["crossflow_both_mixed_peak_u"];
  assert.ok(peak);
  const rows = peak(1, 0.01);
  assert.equal(rows.length, 2);
  for (const row of rows) assert.equal(row.length, 3);
});

await test("Given the _U functions, when listed, then each has a plain function and register.ts associates them all", (): void => {
  const register = readFileSync(new URL("../src/register.ts", import.meta.url), "utf8");
  assert.match(register, /Object\.entries\(uncertain\)/);
  assert.match(register, /associate\(id, fn\)/);
  const names = Object.keys(uncertain);
  assert.equal(names.length, Object.keys(plain).length);
  for (const name of names) {
    assert.ok(name.endsWith("_u"));
    assert.ok(plain[name.slice(0, -2)], `no plain function for ${name}`);
  }
});
