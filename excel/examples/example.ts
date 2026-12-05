import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { load } from "../../wasm/js/ht-hx.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

export async function main(modulePath: string | undefined): Promise<void> {
  if (!modulePath) throw new Error("Usage: node excel/examples/example.ts <module.wasm>");
  setEngine(await load(await readFile(modulePath)));
  const formulas: [string, () => number | number[][]][] = [
    [
      "=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5)",
      (): number => functions.counterflow_effectiveness(2, 0.5),
    ],
    [
      "=HX.SHELL_TUBE_EFFECTIVENESS(2,0.5,2)",
      (): number => functions.shell_tube_effectiveness(2, 0.5, 2),
    ],
    [
      "=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS(2,0.5)",
      (): number => functions.crossflow_unmixed_effectiveness(2, 0.5),
    ],
    [
      "=HX.COUNTERFLOW_LMTD(100,80,20,40)",
      (): number => functions.counterflow_lmtd(100, 80, 20, 40),
    ],
    ["=HX.RATE(0,0,100,20,2,3,4)", (): number[][] => functions.rate(0, 0, 100, 20, 2, 3, 4)],
    [
      "=HX.COUNTERFLOW_EFFECTIVENESS(-1,0.5)",
      (): number => functions.counterflow_effectiveness(-1, 0.5),
    ],
    ["=HX.SHELL_TUBE_MAX_P(1,0.5)", (): number => functions.shell_tube_max_p(1, 0.5)],
  ];
  console.log("Formula | Cell value(s); error hover message");
  for (const [formula, calculate] of formulas) {
    let cell: string;
    try {
      const value = calculate();
      const values = typeof value === "number" ? [value] : value.flat();
      cell = values.map((number: number): string => number.toPrecision(12)).join(" | ");
    } catch (error: unknown) {
      if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
      cell = error.message;
    }
    console.log(`${formula} | ${cell}`);
  }
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  await main(process.argv[2]);
}
