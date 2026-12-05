# Excel add-in

## Status

The Office.js add-in in `excel/` is private. Nothing is published to AppSource or npm.
It exposes the WebAssembly wrapper through Excel custom functions in namespace `HX`.
The XLL chain follows this Office.js chain; this checkout provides the Office.js add-in.

## Functions

Use `=HX.<ID>(...)` in a worksheet. All inputs and results use double precision
(JavaScript numbers and Rust `f64`); there is no Excel `f32` variant.
The table lists arguments in worksheet order and the corresponding Rust function.
All real inputs must be finite. Use consistent units: temperatures in one common
scale (for example degrees C), temperature intervals in K, heat capacity rates
`c_hot`, `c_cold` and conductance `ua` in W/K, and `duty` in W. Other consistent unit
systems work too. NTU = UA/Cmin, Cr = Cmin/Cmax; effectiveness, P, R, F, z and counts
are dimensionless. R may exceed 1.

Arrangement codes are 0 counterflow, 1 parallel flow, 2 shell-and-tube, 3 crossflow
both unmixed, 4 Cmax mixed, 5 Cmin mixed, and 6 both mixed. Arrangement arguments
must be integers in [0, 6]. For dispatchers, `shell_passes` is an integer in
[1, 4294967295] for code 2 and 0 otherwise. Direct shell functions require an
integer count in [1, 4294967295]; `units` has the same positive integer range.
Shell-and-tube means equal shells in counterflow series, each with one shell pass
and an even number of tube passes.

A matrix result spills into adjacent cells in one row. Leave those cells empty.
The result order is NTU, effectiveness for the peak; P, R for `P_AND_R`;
hot, cold for the temperature profiles; and duty, hot outlet, cold outlet for `RATE`.
All other functions return one number.

| Excel name | Arguments with units and ranges, in order | Rust function |
|---|---|---|
| `HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_cmax_mixed_effectiveness` |
| `HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_cmin_mixed_effectiveness` |
| `HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_both_mixed_effectiveness` |
| `HX.CROSSFLOW_CMAX_MIXED_NTU` | `effectiveness`: Dimensionless, finite in [0, 1], below (1-exp(-cr))/cr, or 1 at cr=0.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_cmax_mixed_ntu` |
| `HX.CROSSFLOW_CMIN_MIXED_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_cmin_mixed_ntu` |
| `HX.CROSSFLOW_BOTH_MIXED_PEAK` | `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in (0, 1]. | `crossflow_both_mixed_peak` |
| `HX.CROSSFLOW_BOTH_MIXED_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_both_mixed_ntu` |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite in [0, 1e6].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_unmixed_effectiveness` |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_unmixed_effectiveness_approx` |
| `HX.CROSSFLOW_UNMIXED_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `crossflow_unmixed_ntu` |
| `HX.COUNTERFLOW_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `counterflow_ntu` |
| `HX.PARALLEL_FLOW_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `parallel_flow_ntu` |
| `HX.PHASE_CHANGE_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit. | `phase_change_ntu` |
| `HX.SHELL_TUBE_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].; `r`: Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `shell_tube_correction_factor` |
| `HX.SHELL_TUBE_MAX_P` | `r`: Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `shell_tube_max_p` |
| `HX.CORRECTION_FACTOR` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `p`: Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].; `r`: Capacity rate ratio of the named stream, dimensionless, finite and nonnegative. | `correction_factor` |
| `HX.LOG_MEAN_TEMPERATURE_DIFFERENCE` | `dt_a`: Temperature interval in one common unit, finite and positive.; `dt_b`: Temperature interval in one common unit, finite and positive. | `log_mean_temperature_difference` |
| `HX.COUNTERFLOW_LMTD` | `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite. | `counterflow_lmtd` |
| `HX.PARALLEL_FLOW_LMTD` | `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite. | `parallel_flow_lmtd` |
| `HX.P_AND_R` | `t_in`: Temperature in one common scale, finite.; `t_out`: Temperature in one common scale, finite.; `t_other_in`: Temperature in one common scale, finite.; `t_other_out`: Temperature in one common scale, finite. | `p_and_r` |
| `HX.MEAN_TEMPERATURE_DIFFERENCE` | `a`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite. | `mean_temperature_difference` |
| `HX.UA_FROM_TEMPERATURES` | `a`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite.; `duty`: Heat rate, W, finite and nonnegative. | `ua_from_temperatures` |
| `HX.SHELL_TUBE_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `shell_tube_effectiveness` |
| `HX.SHELL_TUBE_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit for NTU.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `shell_tube_ntu` |
| `HX.SERIES_COUNTERFLOW_EFFECTIVENESS` | `unit_effectiveness`: Unit effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `series_counterflow_effectiveness` |
| `HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS` | `effectiveness`: Combined effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `series_counterflow_unit_effectiveness` |
| `HX.SERIES_PARALLEL_EFFECTIVENESS` | `unit_effectiveness`: Unit effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `series_parallel_effectiveness` |
| `HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS` | `effectiveness`: Combined effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `series_parallel_unit_effectiveness` |
| `HX.COUNTERFLOW_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `counterflow_effectiveness` |
| `HX.PARALLEL_FLOW_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `parallel_flow_effectiveness` |
| `HX.PHASE_CHANGE_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative. | `phase_change_effectiveness` |
| `HX.COUNTERFLOW_TEMPERATURES_AT` | `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `ua`: Conductance, W/K, finite and nonnegative.; `z`: Area fraction from the hot inlet, dimensionless, finite in [0, 1]. | `counterflow_temperatures_at` |
| `HX.PARALLEL_FLOW_TEMPERATURES_AT` | `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `ua`: Conductance, W/K, finite and nonnegative.; `z`: Area fraction from the hot inlet, dimensionless, finite in [0, 1]. | `parallel_flow_temperatures_at` |
| `HX.EFFECTIVENESS` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `ntu`: Total UA/Cmin, dimensionless, finite and nonnegative; unmixed crossflow at most 1e6.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `effectiveness` |
| `HX.RATE` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `ua`: Conductance, W/K, finite and nonnegative; unmixed UA/Cmin at most 1e6. | `rate` |
| `HX.NTU` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit for NTU.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `ntu` |
| `HX.SIZE_UA` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `duty`: Heat rate, W, finite and nonnegative; must be attainable. | `size_ua` |

For `CROSSFLOW_CMIN_MIXED_NTU`, the attainable limit is `1-exp(-1/cr)` for
positive Cr, and 1 at Cr = 0. For shell-and-tube inverses the limit is the
forward effectiveness as NTU tends to infinity. `CROSSFLOW_BOTH_MIXED_NTU`
selects the lower NTU branch; its target must be strictly below the peak.
`NTU` and `SIZE_UA` do not support arrangement 6.

For correction factors, P must stay below the arrangement's attainable limit
and P R below 1; `SHELL_TUBE_MAX_P` gives the shell limit (use P strictly below
it for positive R). `CORRECTION_FACTOR`, `MEAN_TEMPERATURE_DIFFERENCE` and
`UA_FROM_TEMPERATURES` do not support both-mixed crossflow. LMTD end differences
must be positive. `P_AND_R` requires nonzero denominators and a result with
P in [0, 1] and R nonnegative. Rating, sizing and profiles require hot inlet
at least cold inlet; sizing duty must be attainable, and equal inlets require
zero duty. Parallel-series effectiveness must be strictly below `1/(1+cr)`.
See the [Rust source](../src/) and [specifications](../spec/) for the full domains.

## Errors

The cell shows an Excel error. Hover over the cell's error indicator to read
the message supplied by the add-in: `field: reason` if an input field is
available, otherwise just `reason`.

| Core or wrapper failure | Excel cell |
|---|---|
| InvalidInput: an input is outside its domain | `#NUM!` |
| NoValue: valid inputs have no finite result | `#NUM!` |
| NoConvergence: a numerical iteration did not converge | `#VALUE!` |
| Other HtHxError kinds, including a bad wrapper call | `#VALUE!` |

For example, negative NTU gives `#NUM!` with `ntu: must be finite and at least 0`.
A fractional shell count fails the wrapper's integer check and gives `#VALUE!`.
`#N/A` is available in the runtime's error-code table but no current core error
maps to it. Ordinary JavaScript exceptions and WebAssembly traps pass through;
the mapping above applies to `HtHxError` instances.

## How it works

Excel loads the shared runtime page `excel/src/functions.html`. The page loads
Office.js and the ES module `register.js`, compiled from `excel/src/register.ts`.
After Office is ready, it loads the local wasm bytes, calls `setEngine`, installs
the Excel error factory, and associates every function id with its wrapper.
The wrappers in `excel/src/functions.ts` call only the wasm module's `f64` members.
They turn multiple results into one-row matrices and map errors for Excel.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the wrappers' JSDoc; `functions-json --check` detects metadata drift.
The manifest names that metadata, the script, the page and namespace `HX`.
The add-in build compiles erasable TypeScript and copies the runtime resources,
JavaScript wrapper and wasm binary into the destination tree.

The [WebAssembly module](wasm.md) calls the Rust calculations through the C ABI.
The Rust core uses `libm` for transcendental operations. The add-in does not
reimplement the heat-exchanger mathematics; results retain the Rust `f64` bits
through the wrapper, until displayed or formatted by Excel. Use one module
instance per thread and finish reading one result before another call.

## Build and sideload

Owner steps (not run by the gate in Excel):

1. Install Node 22 and the host tools listed below. Build the wasm module using
   the [WebAssembly build steps](wasm.md), or run the gate to prepare
   `target/wasm/ricemath_ht_hx_wasm.wasm`.
2. From the repository root, with the host tools on PATH, build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`,
   using a certificate trusted by the Excel host. Preserve the directory tree.
   The manifest's `https://localhost:3000/...` URLs are sideload placeholders,
   not a published service. Configure deployment URLs and certificates as owner work.
4. In an Excel host that supports custom functions and SharedRuntime 1.1,
   use **Insert > Add-ins > Upload My Add-in** and select the built
   `target/excel/dist/excel/manifest.xml`. Host versions may label this menu differently.
   Keep the HTTPS server running while using the workbook.
5. Enter `=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5)` after initialization. The example
   below shows other formulas and the order of spilled values. Adjust the formula
   argument separator for your Excel locale.

The local manifest check validates the repository's manifest subset and resource
paths. The online `office-addin-manifest validate` is a separate owner check,
not part of the offline gate:

```sh
office-addin-manifest validate target/excel/dist/excel/manifest.xml
```

Sideloading and the online check require the owner's host setup and are not
proofs supplied by the Node tests. Nothing here publishes the add-in.

## Lint and tests

Install development tools outside the checkout (owner setup, not a gate step):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host-tool prefix; the gate and ESLint
configuration use it. These tools are development dependencies of the host setup,
not runtime dependencies of the add-in. The gate never runs `npm install`.

Run `nice -n 10 tools/gate.sh` from the checkout. Its Excel steps are:

- Check `functions.json` against the JSDoc.
- Run strict TypeScript checks on the runtime and every `excel/tests/*.test.ts`.
  The documentation test imports the example, so it is also type-checked.
- Run `typescript-eslint` with strict type checking and warnings as errors on
  `excel/src` and `excel/tests`; check every Excel file with Prettier.
- Check the manifest and its local resources.
- Run every `excel/tests/*.test.ts` under Node with type stripping, against the
  built wasm module and native fixture results. The gate sets
  `RICEMATH_HT_HX_WASM` and `RICEMATH_HT_HX_RESULTS` to those paths.
- Build the add-in into `target/excel/dist`.

The last line of a successful gate is `GATE GREEN`. All checks run offline;
Excel itself is not needed. Fixture replay checks all 37 functions in double
precision against native results. Runtime tests check function associations and
Excel error creation. `excel/tests/docs.test.ts` runs the example, compares each
output line with this document (naming a changed line), compares the source block
with the actual file, and checks that every metadata id appears in the table.

Lint exceptions, if needed, must name a rule and give a reason on the preceding
line: `// eslint-disable-next-line <rule> -- <reason>`.
Keep TypeScript erasable and Prettier clean. The example can also be linted directly:

```sh
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/examples/example.ts
```

## Example

Run [excel/examples/example.ts](../excel/examples/example.ts) from the repository
root, passing the built module path as its first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_ht_hx_wasm.wasm
```

Five formulas cover flow, shell-and-tube, crossflow, LMTD and rating. Numeric cells
are printed with 12 significant digits; the three `RATE` values spill across a row.
Two further formulas show error cells with their hover messages. These printed
values come from the wasm module; this table is an output example, not an oracle.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value(s); error hover message
=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5) | 0.774600326439
=HX.SHELL_TUBE_EFFECTIVENESS(2,0.5,2) | 0.752227200588
=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS(2,0.5) | 0.732409252482
=HX.COUNTERFLOW_LMTD(100,80,20,40) | 60.0000000000
=HX.RATE(0,0,100,20,2,3,4) | 118.368049644 | 40.8159751780 | 59.4560165480
=HX.COUNTERFLOW_EFFECTIVENESS(-1,0.5) | #NUM!: ntu: must be finite and at least 0
=HX.SHELL_TUBE_MAX_P(1,0.5) | #VALUE!: an integer argument is not a whole number in range
```

```ts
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
```
