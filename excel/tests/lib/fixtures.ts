import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

export function numbers(bits: string): number[] {
  if (bits === "-") return [];
  return bits.split(",").map((hex): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}

export function bits(value: number): string {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

export function fixture(at: string, cache: Map<string, string[]>): Record<string, string> {
  const [file, index] = at.split(":");
  assert.ok(file && index);
  let lines = cache.get(file);
  if (!lines) {
    lines = readFileSync(new URL(`../../../tests/${file}`, import.meta.url), "utf8").split(/\r?\n/);
    cache.set(file, lines);
  }
  const header = lines.find((line): boolean => line.length > 0 && !line.startsWith("#"));
  const line = lines[Number(index) - 1];
  assert.ok(header && line && !line.startsWith("#"));
  const values = line.split("\t");
  assert.equal(values.length, header.split("\t").length);
  return Object.fromEntries(
    header.split("\t").map((key, i): [string, string] => [key, values[i] ?? ""]),
  );
}

export function results(path: string): string[][] {
  const lines = readFileSync(path, "utf8").trim().split(/\r?\n/);
  const end = lines.pop();
  assert.match(end ?? "", /^END \d+$/);
  assert.equal(lines.length, Number(end?.slice(4)));
  return lines.map((line): string[] => {
    const fields = line.split("\t");
    assert.equal(fields.length, 8);
    assert.equal(fields[0], "R");
    assert.ok(fields[1] === "f64" || fields[1] === "f32");
    return fields;
  });
}
