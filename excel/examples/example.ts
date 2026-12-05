import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/ht-hx.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export async function main(modulePath: string | undefined): Promise<void> {
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  setEngine(await load(await readFile(modulePath)));
  const formulas: [(...args: number[]) => number | number[][], number[]][] = [
    [functions.counterflow_effectiveness, [2, 0.5]],
    [functions.shell_tube_effectiveness, [2, 0.5, 2]],
    [functions.crossflow_unmixed_effectiveness, [2, 0.5]],
    [functions.counterflow_lmtd, [100, 80, 20, 40]],
    [functions.rate, [0, 0, 100, 20, 2, 3, 4]],
    [functions.counterflow_effectiveness, [-1, 0.5]],
    [functions.shell_tube_max_p, [1, 0.5]],
  ];
  console.log("Formula | Cell value(s); error hover message");
  for (const [calculate, args] of formulas) {
    let cell: string;
    try {
      const value = calculate(...args);
      const values = typeof value === "number" ? [value] : value.flat();
      cell = values.map((number: number): string => number.toPrecision(12)).join(" | ");
    } catch (error: unknown) {
      if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
      cell = error.message;
    }
    console.log(`=HX.${calculate.name.toUpperCase()}(${args.join(",")}) | ${cell}`);
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  await main(process.argv[2]);
}
