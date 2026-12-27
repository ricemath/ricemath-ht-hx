# HX functions, for Excel

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

`HX` is the Excel function set of the `ricemath-ht-hx` library. You type it in a cell, for example `=HX.COUNTERFLOW_EFFECTIVENESS(2, 0.5)`.

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
For example, you can find how much cold water warms as hot water flows past it in separate pipes.
You supply the flow conditions and the ability of the device to pass heat.
The library gives numbers that your program can use.

## Install

There are two add-ins. Both give the same functions with the same names.

- **Office add-in** (this page): works in Excel on the web, Mac and Windows. It needs a web server on your computer and an Excel that supports custom functions. Choose it when you use Mac or the web.
- **XLL add-in**: works in 64-bit Excel for Windows only. It needs no web server and is faster on large sheets. Choose it when you use Windows desktop Excel. See the [XLL page](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel-xll.md) for its install steps.

Load only one of them in an Excel session.

Neither add-in is in a store or a package registry. Build them from a checkout. Supported: Excel with custom functions and SharedRuntime 1.1 (Office add-in), and 64-bit Excel for Windows (XLL). Import line: none. The functions work in any cell after the add-in loads.

Do these steps by hand on your computer:

1. Install Node 22 and the host tools listed below. Build the wasm module using
   the [WebAssembly build steps](wasm.md), or use the build to make
   `target/wasm/ricemath_ht_hx_wasm.wasm`.
2. From the repository root, with the host tools on PATH, build the add-in:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS document root on `localhost:3000`,
   using a certificate trusted by the Excel host. Preserve the directory tree.
   The manifest's `https://localhost:3000/...` URLs are sideload placeholders,
   not a published service. Configure deployment URLs and certificates yourself.
4. In an Excel host that supports custom functions and SharedRuntime 1.1,
   use **Insert > Add-ins > Upload My Add-in** and select the built
   `target/excel/dist/excel/manifest.xml`. Host versions may label this menu differently.
   Keep the HTTPS server running while using the workbook.
5. Enter `=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5)` after initialization. The example
   below shows other formulas and the order of spilled values. Adjust the formula
   argument separator for your Excel locale.

The local manifest check validates the supported subset and resource paths.
The online validator is a separate check that you can run:

```sh
office-addin-manifest validate target/excel/dist/excel/manifest.xml
```

## Quick start

From the repository root, pass the wasm path to [the example](../excel/examples/example.ts):

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_ht_hx_wasm.wasm
```

Five wasm formulas cover flow, shell-and-tube, crossflow, LMTD and rating with
12 significant digits; `RATE` spills three values. Two more show error hover messages.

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
```

## Functions

Every input is one number, typed in the formula or taken from one cell. Every function gives double precision. Use one temperature scale in a formula. Use units that fit each other. The add-in does not convert units. Copy a formula down a column to calculate many rows. Adjust the argument separator (comma or semicolon) for your Excel locale.

A function that gives more than one number fills one row of cells to the right (a spill). Make sure those cells are empty.

Arrangement codes: 0 counterflow, 1 parallel flow, 2 shell-and-tube, 3 crossflow both unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed. `shell_passes` is a whole number from 1 to 4294967295 for code 2, and 0 for the other codes.

### Words to know

- **Stream:** one flow of liquid or gas through the exchanger.
- **Inlet and outlet:** the places where a stream enters and leaves the exchanger.
- **Temperature:** a measure of how hot a stream is, for example in degrees Celsius (°C).
- **Temperature difference:** the amount by which two temperatures differ, in kelvins (K) or degrees Celsius.
- **Heat duty:** heat moved per second, for example in watts (W).
- **Heat capacity rate:** heat needed per second to warm a stream by one degree, for example in W/K.
- **Cmin and Cmax:** the smaller and larger heat capacity rates of the two streams.
- **Capacity ratio (Cr):** Cmin divided by Cmax, with no unit.
- **Conductance (UA):** the ability of the whole exchanger to pass heat, for example in W/K.
- **Number of transfer units (NTU):** conductance divided by Cmin, a measure of exchanger size with no unit.
- **Effectiveness:** the actual heat duty divided by the largest possible duty for the inlet conditions.
- **Counterflow:** the two streams move in opposite directions.
- **Parallel flow:** the two streams move in the same direction.
- **Crossflow:** the two streams move across each other's direction.
- **Mixed stream:** a stream that can mix across its width inside the exchanger.
- **Unmixed stream:** a stream kept in separate channels across its width inside the exchanger.
- **Phase change:** a liquid becomes a gas, or a gas becomes a liquid, at a fixed temperature in this model.
- **Shell and tube:** one stream moves inside tubes and the other moves around them inside a casing.
- **Shell pass:** one passage through a casing; this library models equal casings in counterflow series.
- **Tube pass:** one passage through the tubes; each casing here has an even number of tube passes.
- **Series:** several exchanger units connected so each stream passes through them in turn.
- **Log mean temperature difference (LMTD):** a mean of the two end temperature differences that accounts for their change along an exchanger.
- **Correction factor (F):** a number that adjusts counterflow LMTD for another flow arrangement.
- **P:** the temperature change of a chosen stream divided by the difference between the other inlet and its inlet.
- **R:** the temperature change of the other stream divided by that of the chosen stream.
- **Arrangement:** the selected flow direction and mixing pattern.
- **Finite number:** a number that is neither infinity nor NaN, the special value for an undefined number.
- **Natural logarithm and exponential:** inverse number operations based on the mathematical constant e, about 2.718.
- **Solver:** a calculation that tries successive values until it finds the requested answer.

Not in this language: p_and_r_batch, abs, exp, exp_m1, from_f64, is_finite, is_nan, ln, ln_1p, max, min, sqrt, to_f64, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate, correction_factor_u, correction_factor_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.

| Excel name | Inputs in order | Section |
|---|---|---|
| `HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS` | `ntu`, `cr` | [CROSSFLOW_CMAX_MIXED_EFFECTIVENESS](#hxcrossflow_cmax_mixed_effectiveness) |
| `HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS` | `ntu`, `cr` | [CROSSFLOW_CMIN_MIXED_EFFECTIVENESS](#hxcrossflow_cmin_mixed_effectiveness) |
| `HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS` | `ntu`, `cr` | [CROSSFLOW_BOTH_MIXED_EFFECTIVENESS](#hxcrossflow_both_mixed_effectiveness) |
| `HX.CROSSFLOW_CMAX_MIXED_NTU` | `effectiveness`, `cr` | [CROSSFLOW_CMAX_MIXED_NTU](#hxcrossflow_cmax_mixed_ntu) |
| `HX.CROSSFLOW_CMIN_MIXED_NTU` | `effectiveness`, `cr` | [CROSSFLOW_CMIN_MIXED_NTU](#hxcrossflow_cmin_mixed_ntu) |
| `HX.CROSSFLOW_BOTH_MIXED_PEAK` | `cr` | [CROSSFLOW_BOTH_MIXED_PEAK](#hxcrossflow_both_mixed_peak) |
| `HX.CROSSFLOW_BOTH_MIXED_NTU` | `effectiveness`, `cr` | [CROSSFLOW_BOTH_MIXED_NTU](#hxcrossflow_both_mixed_ntu) |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS` | `ntu`, `cr` | [CROSSFLOW_UNMIXED_EFFECTIVENESS](#hxcrossflow_unmixed_effectiveness) |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX` | `ntu`, `cr` | [CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX](#hxcrossflow_unmixed_effectiveness_approx) |
| `HX.CROSSFLOW_UNMIXED_NTU` | `effectiveness`, `cr` | [CROSSFLOW_UNMIXED_NTU](#hxcrossflow_unmixed_ntu) |
| `HX.COUNTERFLOW_NTU` | `effectiveness`, `cr` | [COUNTERFLOW_NTU](#hxcounterflow_ntu) |
| `HX.PARALLEL_FLOW_NTU` | `effectiveness`, `cr` | [PARALLEL_FLOW_NTU](#hxparallel_flow_ntu) |
| `HX.PHASE_CHANGE_NTU` | `effectiveness` | [PHASE_CHANGE_NTU](#hxphase_change_ntu) |
| `HX.SHELL_TUBE_CORRECTION_FACTOR` | `p`, `r`, `shell_passes` | [SHELL_TUBE_CORRECTION_FACTOR](#hxshell_tube_correction_factor) |
| `HX.SHELL_TUBE_MAX_P` | `r`, `shell_passes` | [SHELL_TUBE_MAX_P](#hxshell_tube_max_p) |
| `HX.CORRECTION_FACTOR` | `arrangement`, `shell_passes`, `p`, `r` | [CORRECTION_FACTOR](#hxcorrection_factor) |
| `HX.LOG_MEAN_TEMPERATURE_DIFFERENCE` | `dt_a`, `dt_b` | [LOG_MEAN_TEMPERATURE_DIFFERENCE](#hxlog_mean_temperature_difference) |
| `HX.COUNTERFLOW_LMTD` | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | [COUNTERFLOW_LMTD](#hxcounterflow_lmtd) |
| `HX.PARALLEL_FLOW_LMTD` | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | [PARALLEL_FLOW_LMTD](#hxparallel_flow_lmtd) |
| `HX.P_AND_R` | `t_in`, `t_out`, `t_other_in`, `t_other_out` | [P_AND_R](#hxp_and_r) |
| `HX.MEAN_TEMPERATURE_DIFFERENCE` | `a`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | [MEAN_TEMPERATURE_DIFFERENCE](#hxmean_temperature_difference) |
| `HX.UA_FROM_TEMPERATURES` | `a`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out`, `duty` | [UA_FROM_TEMPERATURES](#hxua_from_temperatures) |
| `HX.SHELL_TUBE_EFFECTIVENESS` | `ntu`, `cr`, `shell_passes` | [SHELL_TUBE_EFFECTIVENESS](#hxshell_tube_effectiveness) |
| `HX.SHELL_TUBE_NTU` | `effectiveness`, `cr`, `shell_passes` | [SHELL_TUBE_NTU](#hxshell_tube_ntu) |
| `HX.SERIES_COUNTERFLOW_EFFECTIVENESS` | `unit_effectiveness`, `cr`, `units` | [SERIES_COUNTERFLOW_EFFECTIVENESS](#hxseries_counterflow_effectiveness) |
| `HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS` | `effectiveness`, `cr`, `units` | [SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS](#hxseries_counterflow_unit_effectiveness) |
| `HX.SERIES_PARALLEL_EFFECTIVENESS` | `unit_effectiveness`, `cr`, `units` | [SERIES_PARALLEL_EFFECTIVENESS](#hxseries_parallel_effectiveness) |
| `HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS` | `effectiveness`, `cr`, `units` | [SERIES_PARALLEL_UNIT_EFFECTIVENESS](#hxseries_parallel_unit_effectiveness) |
| `HX.COUNTERFLOW_EFFECTIVENESS` | `ntu`, `cr` | [COUNTERFLOW_EFFECTIVENESS](#hxcounterflow_effectiveness) |
| `HX.PARALLEL_FLOW_EFFECTIVENESS` | `ntu`, `cr` | [PARALLEL_FLOW_EFFECTIVENESS](#hxparallel_flow_effectiveness) |
| `HX.PHASE_CHANGE_EFFECTIVENESS` | `ntu` | [PHASE_CHANGE_EFFECTIVENESS](#hxphase_change_effectiveness) |
| `HX.COUNTERFLOW_TEMPERATURES_AT` | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` | [COUNTERFLOW_TEMPERATURES_AT](#hxcounterflow_temperatures_at) |
| `HX.PARALLEL_FLOW_TEMPERATURES_AT` | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` | [PARALLEL_FLOW_TEMPERATURES_AT](#hxparallel_flow_temperatures_at) |
| `HX.EFFECTIVENESS` | `arrangement`, `shell_passes`, `ntu`, `cr` | [EFFECTIVENESS](#hxeffectiveness) |
| `HX.RATE` | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua` | [RATE](#hxrate) |
| `HX.NTU` | `arrangement`, `shell_passes`, `effectiveness`, `cr` | [NTU](#hxntu) |
| `HX.SIZE_UA` | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `duty` | [SIZE_UA](#hxsize_ua) |
| `HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR` | `p`, `r` | [CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR](#hxcrossflow_both_mixed_correction_factor) |
| `HX.SHELL_F_P` | `ntu1`, `r` | [SHELL_F_P](#hxshell_f_p) |
| `HX.SHELL_F_NTU1` | `p`, `r` | [SHELL_F_NTU1](#hxshell_f_ntu1) |
| `HX.SHELL_F_CORRECTION_FACTOR` | `p`, `r` | [SHELL_F_CORRECTION_FACTOR](#hxshell_f_correction_factor) |
| `HX.SHELL_J_P` | `ntu1`, `r` | [SHELL_J_P](#hxshell_j_p) |
| `HX.SHELL_J_NTU1` | `p`, `r` | [SHELL_J_NTU1](#hxshell_j_ntu1) |
| `HX.SHELL_J_CORRECTION_FACTOR` | `p`, `r` | [SHELL_J_CORRECTION_FACTOR](#hxshell_j_correction_factor) |
| `HX.SHELL_X_P` | `ntu1`, `r` | [SHELL_X_P](#hxshell_x_p) |
| `HX.SHELL_X_NTU1` | `p`, `r` | [SHELL_X_NTU1](#hxshell_x_ntu1) |
| `HX.SHELL_X_CORRECTION_FACTOR` | `p`, `r` | [SHELL_X_CORRECTION_FACTOR](#hxshell_x_correction_factor) |
| `HX.SHELL_J2_P` | `ntu1`, `r` | [SHELL_J2_P](#hxshell_j2_p) |
| `HX.SHELL_J2_NTU1` | `p`, `r` | [SHELL_J2_NTU1](#hxshell_j2_ntu1) |
| `HX.SHELL_J2_CORRECTION_FACTOR` | `p`, `r` | [SHELL_J2_CORRECTION_FACTOR](#hxshell_j2_correction_factor) |

### `HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `=HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS(2, 0.5)
```

Cell value:

```text
0.702012715280
```

- **Method:** Uses the Cmax-mixed exponential relation.

### `HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `=HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS(2, 0.5)
```

Cell value:

```text
0.717546436149
```

- **Method:** Uses the Cmin-mixed exponential relation.

### `HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:** `=HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS(2, 0.5)
```

Cell value:

```text
0.690843424923
```

- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `HX.CROSSFLOW_CMAX_MIXED_NTU`

- **In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `=HX.CROSSFLOW_CMAX_MIXED_NTU(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_CMAX_MIXED_NTU(0.6, 0.5)
```

Cell value:

```text
1.24949292848
```

- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `HX.CROSSFLOW_CMIN_MIXED_NTU`

- **In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `=HX.CROSSFLOW_CMIN_MIXED_NTU(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_CMIN_MIXED_NTU(0.6, 0.5)
```

Cell value:

```text
1.22551503270
```

- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `HX.CROSSFLOW_BOTH_MIXED_PEAK`

- **In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:** `=HX.CROSSFLOW_BOTH_MIXED_PEAK(cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. The result fills one row of cells to the right.
- **Errors:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_BOTH_MIXED_PEAK(0.5)
```

Cell value:

```text
4.10276484854 | 0.742485524064
```

- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `HX.CROSSFLOW_BOTH_MIXED_NTU`

- **In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:** `=HX.CROSSFLOW_BOTH_MIXED_NTU(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_BOTH_MIXED_NTU(0.5, 0.5)
```

Cell value:

```text
0.861161406281
```

- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:** `=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite in [0, 1000000] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS(2, 0.5)
```

Cell value:

```text
0.732409252482
```

- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX`

- **In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:** `=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX(2, 0.5)
```

Cell value:

```text
0.738758462542
```

- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `HX.CROSSFLOW_UNMIXED_NTU`

- **In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:** `=HX.CROSSFLOW_UNMIXED_NTU(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CROSSFLOW_UNMIXED_NTU(0.6, 0.5)
```

Cell value:

```text
1.20487786038
```

- **Method:** Solves the exact forward series for NTU within its input limit.

### `HX.COUNTERFLOW_NTU`

- **In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:** `=HX.COUNTERFLOW_NTU(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.COUNTERFLOW_NTU(0.6, 0.5)
```

Cell value:

```text
1.11923157587
```

- **Method:** Uses the inverse counterflow relation with a logarithm.

### `HX.PARALLEL_FLOW_NTU`

- **In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:** `=HX.PARALLEL_FLOW_NTU(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.PARALLEL_FLOW_NTU(0.6, 0.5)
```

Cell value:

```text
1.53505672866
```

- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `HX.PHASE_CHANGE_NTU`

- **In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:** `=HX.PHASE_CHANGE_NTU(effectiveness)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.PHASE_CHANGE_NTU(0.6)
```

Cell value:

```text
0.916290731874
```

- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `HX.SHELL_TUBE_CORRECTION_FACTOR`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:** `=HX.SHELL_TUBE_CORRECTION_FACTOR(p, r, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | number in one cell | no unit | ratio R of the stream temperature changes | finite and at least 0 |
| `shell_passes` | number in one cell | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** Correction factor F, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SHELL_TUBE_CORRECTION_FACTOR(0.3, 0.5, 2)
```

Cell value:

```text
0.996849195053
```

- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `HX.SHELL_TUBE_MAX_P`

- **In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:** `=HX.SHELL_TUBE_MAX_P(r, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number in one cell | no unit | ratio R of the stream temperature changes | finite and at least 0 |
| `shell_passes` | number in one cell | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** The limiting P, with no unit; use a smaller P when R is positive. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SHELL_TUBE_MAX_P(0.5, 1)
```

Cell value:

```text
0.763932022500
```

- **Method:** Finds the one-shell limit and combines the equal shells.

### `HX.CORRECTION_FACTOR`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:** `=HX.CORRECTION_FACTOR(arrangement, shell_passes, p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `p` | number in one cell | no unit | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | number in one cell | no unit | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** Correction factor F, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.CORRECTION_FACTOR(2, 1, 0.3, 0.5)
```

Cell value:

```text
0.987281200315
```

- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `HX.LOG_MEAN_TEMPERATURE_DIFFERENCE`

- **In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:** `=HX.LOG_MEAN_TEMPERATURE_DIFFERENCE(dt_a, dt_b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dt_a` | number in one cell | K or °C difference | first end difference | finite and greater than 0 |
| `dt_b` | number in one cell | same difference unit | second end difference | finite and greater than 0 |

- **Result:** The log mean temperature difference, in the input difference unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.LOG_MEAN_TEMPERATURE_DIFFERENCE(60, 40)
```

Cell value:

```text
49.3260692475
```

- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `HX.COUNTERFLOW_LMTD`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:** `=HX.COUNTERFLOW_LMTD(t_hot_in, t_hot_out, t_cold_in, t_cold_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number in one cell | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number in one cell | same temperature unit | cold outlet temperature | any finite value |

- **Result:** LMTD in K or °C difference. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.COUNTERFLOW_LMTD(100, 80, 20, 40)
```

Cell value:

```text
60.0000000000
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `HX.PARALLEL_FLOW_LMTD`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:** `=HX.PARALLEL_FLOW_LMTD(t_hot_in, t_hot_out, t_cold_in, t_cold_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number in one cell | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number in one cell | same temperature unit | cold outlet temperature | any finite value |

- **Result:** LMTD in K or °C difference. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.PARALLEL_FLOW_LMTD(100, 80, 20, 40)
```

Cell value:

```text
57.7078016356
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `HX.P_AND_R`

- **In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:** `=HX.P_AND_R(t_in, t_out, t_other_in, t_other_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_in` | number in one cell | °C or K | chosen stream inlet | any finite value |
| `t_out` | number in one cell | same temperature unit | chosen stream outlet | any finite value |
| `t_other_in` | number in one cell | same temperature unit | other stream inlet | any finite value |
| `t_other_out` | number in one cell | same temperature unit | other stream outlet | any finite value |

- **Result:** A pair `[p, r]`, with no unit. The result fills one row of cells to the right.
- **Errors:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.P_AND_R(100, 80, 20, 40)
```

Cell value:

```text
0.250000000000 | 1.00000000000
```

- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `HX.MEAN_TEMPERATURE_DIFFERENCE`

- **In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:** `=HX.MEAN_TEMPERATURE_DIFFERENCE(a, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number in one cell | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number in one cell | same temperature unit | cold outlet temperature | any finite value |

- **Result:** The corrected mean temperature difference in K or °C difference. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.MEAN_TEMPERATURE_DIFFERENCE(0, 0, 100, 80, 20, 40)
```

Cell value:

```text
60.0000000000
```

- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `HX.UA_FROM_TEMPERATURES`

- **In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:** `=HX.UA_FROM_TEMPERATURES(a, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number in one cell | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number in one cell | same temperature unit | cold outlet temperature | any finite value |
| `duty` | number in one cell | W | heat to move per second | finite and at least 0 |

- **Result:** Conductance in W/K. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.UA_FROM_TEMPERATURES(0, 0, 100, 80, 20, 40, 100)
```

Cell value:

```text
1.66666666667
```

- **Method:** Divides duty by the corrected mean temperature difference.

### `HX.SHELL_TUBE_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:** `=HX.SHELL_TUBE_EFFECTIVENESS(ntu, cr, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shell_passes` | number in one cell | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SHELL_TUBE_EFFECTIVENESS(2, 0.5, 2)
```

Cell value:

```text
0.752227200588
```

- **Method:** Computes one shell and combines equal shells in counterflow series.

### `HX.SHELL_TUBE_NTU`

- **In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:** `=HX.SHELL_TUBE_NTU(effectiveness, cr, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shell_passes` | number in one cell | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SHELL_TUBE_NTU(0.6, 0.5, 2)
```

Cell value:

```text
1.15002323528
```

- **Method:** Undoes the shell combination and then the one-shell relation.

### `HX.SERIES_COUNTERFLOW_EFFECTIVENESS`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:** `=HX.SERIES_COUNTERFLOW_EFFECTIVENESS(unit_effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | number in one cell | no unit | one-unit effectiveness | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | number in one cell | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** Effectiveness of the group, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SERIES_COUNTERFLOW_EFFECTIVENESS(0.5, 0.5, 3)
```

Cell value:

```text
0.826086956522
```

- **Method:** Uses the counterflow series combination.

### `HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:** `=HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS(effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | whole-group effectiveness | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | number in one cell | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** Effectiveness of one unit, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS(0.6, 0.5, 3)
```

Cell value:

```text
0.290851692482
```

- **Method:** Uses the counterflow series combination in reverse.

### `HX.SERIES_PARALLEL_EFFECTIVENESS`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:** `=HX.SERIES_PARALLEL_EFFECTIVENESS(unit_effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | number in one cell | no unit | one-unit effectiveness | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | number in one cell | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** Effectiveness of the group, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SERIES_PARALLEL_EFFECTIVENESS(0.5, 0.5, 3)
```

Cell value:

```text
0.656250000000
```

- **Method:** Uses the parallel series combination.

### `HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:** `=HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS(effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number in one cell | no unit | whole-group effectiveness | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | number in one cell | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** Effectiveness of one unit, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS(0.6, 0.5, 3)
```

Cell value:

```text
0.357227411092
```

- **Method:** Uses the parallel series combination in reverse.

### `HX.COUNTERFLOW_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:** `=HX.COUNTERFLOW_EFFECTIVENESS(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.COUNTERFLOW_EFFECTIVENESS(2, 0.5)
```

Cell value:

```text
0.774600326439
```

- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `HX.PARALLEL_FLOW_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:** `=HX.PARALLEL_FLOW_EFFECTIVENESS(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.PARALLEL_FLOW_EFFECTIVENESS(2, 0.5)
```

Cell value:

```text
0.633475287755
```

- **Method:** Uses the parallel-flow exponential relation.

### `HX.PHASE_CHANGE_EFFECTIVENESS`

- **In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:** `=HX.PHASE_CHANGE_EFFECTIVENESS(ntu)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.PHASE_CHANGE_EFFECTIVENESS(2)
```

Cell value:

```text
0.864664716763
```

- **Method:** Uses the zero-capacity-ratio exponential relation.

### `HX.COUNTERFLOW_TEMPERATURES_AT`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:** `=HX.COUNTERFLOW_TEMPERATURES_AT(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number in one cell | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number in one cell | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | number in one cell | W/K | exchanger conductance | finite and at least 0 |
| `z` | number in one cell | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. The result fills one row of cells to the right.
- **Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.COUNTERFLOW_TEMPERATURES_AT(100, 20, 2, 3, 4, 0.5)
```

Cell value:

```text
65.5211504402 | 36.4701168414
```

- **Method:** Uses the rating result and the temperature profile for counterflow.

### `HX.PARALLEL_FLOW_TEMPERATURES_AT`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:** `=HX.PARALLEL_FLOW_TEMPERATURES_AT(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number in one cell | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number in one cell | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | number in one cell | W/K | exchanger conductance | finite and at least 0 |
| `z` | number in one cell | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. The result fills one row of cells to the right.
- **Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.PARALLEL_FLOW_TEMPERATURES_AT(100, 20, 2, 3, 4, 0.5)
```

Cell value:

```text
61.0660289362 | 45.9559807092
```

- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `HX.EFFECTIVENESS`

- **In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:** `=HX.EFFECTIVENESS(arrangement, shell_passes, ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `ntu` | number in one cell | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** Effectiveness, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.EFFECTIVENESS(0, 0, 2, 0.5)
```

Cell value:

```text
0.774600326439
```

- **Method:** Calls the effectiveness function for the selected arrangement.

### `HX.RATE`

- **In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:** `=HX.RATE(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number in one cell | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number in one cell | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | number in one cell | W/K | exchanger conductance | finite and at least 0 |

- **Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. The result fills one row of cells to the right.
- **Errors:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.RATE(0, 0, 100, 20, 2, 3, 4)
```

Cell value:

```text
118.368049644 | 40.8159751780 | 59.4560165480
```

- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `HX.NTU`

- **In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:** `=HX.NTU(arrangement, shell_passes, effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `effectiveness` | number in one cell | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number in one cell | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** NTU, with no unit. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.NTU(0, 0, 0.6, 0.5)
```

Cell value:

```text
1.11923157587
```

- **Method:** Calls the inverse function for the selected arrangement.

### `HX.SIZE_UA`

- **In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:** `=HX.SIZE_UA(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | number in one cell | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | number in one cell | none |  | see meaning |
| `t_hot_in` | number in one cell | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number in one cell | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number in one cell | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number in one cell | W/K | cold heat capacity rate | finite and greater than 0 |
| `duty` | number in one cell | W | heat to move per second | finite and at least 0 |

- **Result:** Conductance in W/K. The result is one number in the cell.
- **Errors:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a whole-number argument is fractional or out of range, or when a solver does not finish.
- **Example:**

```text
=HX.SIZE_UA(0, 0, 100, 20, 2, 3, 100)
```

Cell value:

```text
2.65099651367
```

- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

- **Call:** `=HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Temperature effectiveness of the named stream, dimensionless, finite in [0, 1] | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio of the named stream, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR(0.3, 0.5)
```

Cell value:

```text
0.987264640505
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_F_P`

- **In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

- **Call:** `=HX.SHELL_F_P(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number in one cell | no unit | Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_F_P(1, 0.5)
```

Cell value:

```text
0.564733401606
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_F_NTU1`

- **In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

- **Call:** `=HX.SHELL_F_NTU1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_F_NTU1(0.3, 0.5)
```

Cell value:

```text
0.388312028882
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_F_CORRECTION_FACTOR`

- **In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

- **Call:** `=HX.SHELL_F_CORRECTION_FACTOR(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_F_CORRECTION_FACTOR(0.3, 0.5)
```

Cell value:

```text
1.00000000000
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_J_P`

- **In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

- **Call:** `=HX.SHELL_J_P(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number in one cell | no unit | Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_J_P(1, 0.5)
```

Cell value:

```text
0.541853672402
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_J_NTU1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

- **Call:** `=HX.SHELL_J_NTU1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_J_NTU1(0.3, 0.5)
```

Cell value:

```text
0.393135751039
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_J_CORRECTION_FACTOR`

- **In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

- **Call:** `=HX.SHELL_J_CORRECTION_FACTOR(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_J_CORRECTION_FACTOR(0.3, 0.5)
```

Cell value:

```text
0.987730136105
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_X_P`

- **In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

- **Call:** `=HX.SHELL_X_P(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number in one cell | no unit | Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_X_P(1, 0.5)
```

Cell value:

```text
0.547489833881
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_X_NTU1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

- **Call:** `=HX.SHELL_X_NTU1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_X_NTU1(0.3, 0.5)
```

Cell value:

```text
0.392606003087
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_X_CORRECTION_FACTOR`

- **In plain words:** Gives the correction factor of a TEMA X shell.

- **Call:** `=HX.SHELL_X_CORRECTION_FACTOR(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_X_CORRECTION_FACTOR(0.3, 0.5)
```

Cell value:

```text
0.989062892133
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_J2_P`

- **In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

- **Call:** `=HX.SHELL_J2_P(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number in one cell | no unit | Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_J2_P(1, 0.5)
```

Cell value:

```text
0.539787736227
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_J2_NTU1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

- **Call:** `=HX.SHELL_J2_NTU1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_J2_NTU1(0.3, 0.5)
```

Cell value:

```text
0.393319567088
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

### `HX.SHELL_J2_CORRECTION_FACTOR`

- **In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

- **Call:** `=HX.SHELL_J2_CORRECTION_FACTOR(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number in one cell | no unit | Shell-side temperature effectiveness P, dimensionless, finite and nonnegative | see meaning |
| `r` | number in one cell | no unit | Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative | see meaning |

- **Result:** One number with no unit, in the cell.
- **Errors:** An input is outside its allowed range, or no finite result exists. The cell shows `#NUM!` when an input is outside its limits or no finite result exists. Correct the input that the hover message names. It shows `#VALUE!` when a solver does not finish.
- **Example:** (run for this row on the built module)

```text
=HX.SHELL_J2_CORRECTION_FACTOR(0.3, 0.5)
```

Cell value:

```text
0.987268525075
```

- **Method:** Calls the library function of the same name through the WebAssembly module.

## Uncertainty

Use this part when each input is a measured number with a standard deviation. Skip it if you have only plain numbers. Every formula in the Functions part works as before: existing formulas do not change.

A cell holds one number, so the same name cannot give a value and a standard deviation. Each function above has a second function with `_U` at the end. It takes the same inputs in the same order, then one standard deviation for each real input in the same order. A whole-number input (an arrangement code, a shell count or a unit count) is exact and has no standard deviation. A standard deviation has the unit of its input; for a temperature it is a temperature difference. An empty standard deviation cell counts as 0, which is an exact input.

The result is a row of three cells for each output: value, std_dev, note. A function with more than one output fills one row for each output. The value has the same bits as the plain formula.

| Plain formula | Uncertain formula |
|---|---|
| `=HX.COUNTERFLOW_EFFECTIVENESS(2, 0.5)` | `=HX.COUNTERFLOW_EFFECTIVENESS_U(2, 0.5, 0.1, 0.02)` |
| 0.774600326439 | 0.774600326439 \| 0.0143958996831 \| (empty) |

The note cell is empty, or it has the text `near_limit: cr` when the input `cr` is within 2 standard deviations of its range limit. The result is still complete. `=HX.COUNTERFLOW_EFFECTIVENESS_U(2, 0.99, 0.1, 0.02)` gives 0.668888864165, 0.0120355530717 and `near_limit: cr`.

An output can have no value because the formula changes across a seam by more than 1 % of its standard deviation. Then the first two cells show `#N/A` and the note cell gives the reason. The other outputs are normal. If no output is left, the formula shows an error.

A refused call (a negative, infinite or NaN standard deviation, or an input outside its range) shows the error of a plain call, for example `#NUM!` with the name of the input in the hover message.

| Function | Arguments |
|---|---|
| `HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.CROSSFLOW_CMAX_MIXED_NTU_U` | effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.CROSSFLOW_CMIN_MIXED_NTU_U` | effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.CROSSFLOW_BOTH_MIXED_PEAK_U` | cr, sd_cr |
| `HX.CROSSFLOW_BOTH_MIXED_NTU_U` | effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.CROSSFLOW_UNMIXED_NTU_U` | effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.COUNTERFLOW_NTU_U` | effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.PARALLEL_FLOW_NTU_U` | effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.PHASE_CHANGE_NTU_U` | effectiveness, sd_effectiveness |
| `HX.SHELL_TUBE_CORRECTION_FACTOR_U` | p, r, shell_passes, sd_p, sd_r |
| `HX.SHELL_TUBE_MAX_P_U` | r, shell_passes, sd_r |
| `HX.CORRECTION_FACTOR_U` | arrangement, shell_passes, p, r, sd_p, sd_r |
| `HX.LOG_MEAN_TEMPERATURE_DIFFERENCE_U` | dt_a, dt_b, sd_dt_a, sd_dt_b |
| `HX.COUNTERFLOW_LMTD_U` | t_hot_in, t_hot_out, t_cold_in, t_cold_out, sd_t_hot_in, sd_t_hot_out, sd_t_cold_in, sd_t_cold_out |
| `HX.PARALLEL_FLOW_LMTD_U` | t_hot_in, t_hot_out, t_cold_in, t_cold_out, sd_t_hot_in, sd_t_hot_out, sd_t_cold_in, sd_t_cold_out |
| `HX.P_AND_R_U` | t_in, t_out, t_other_in, t_other_out, sd_t_in, sd_t_out, sd_t_other_in, sd_t_other_out |
| `HX.MEAN_TEMPERATURE_DIFFERENCE_U` | a, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, sd_t_hot_in, sd_t_hot_out, sd_t_cold_in, sd_t_cold_out |
| `HX.UA_FROM_TEMPERATURES_U` | a, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty, sd_t_hot_in, sd_t_hot_out, sd_t_cold_in, sd_t_cold_out, sd_duty |
| `HX.SHELL_TUBE_EFFECTIVENESS_U` | ntu, cr, shell_passes, sd_ntu, sd_cr |
| `HX.SHELL_TUBE_NTU_U` | effectiveness, cr, shell_passes, sd_effectiveness, sd_cr |
| `HX.SERIES_COUNTERFLOW_EFFECTIVENESS_U` | unit_effectiveness, cr, units, sd_unit_effectiveness, sd_cr |
| `HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS_U` | effectiveness, cr, units, sd_effectiveness, sd_cr |
| `HX.SERIES_PARALLEL_EFFECTIVENESS_U` | unit_effectiveness, cr, units, sd_unit_effectiveness, sd_cr |
| `HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS_U` | effectiveness, cr, units, sd_effectiveness, sd_cr |
| `HX.COUNTERFLOW_EFFECTIVENESS_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.PARALLEL_FLOW_EFFECTIVENESS_U` | ntu, cr, sd_ntu, sd_cr |
| `HX.PHASE_CHANGE_EFFECTIVENESS_U` | ntu, sd_ntu |
| `HX.COUNTERFLOW_TEMPERATURES_AT_U` | t_hot_in, t_cold_in, c_hot, c_cold, ua, z, sd_t_hot_in, sd_t_cold_in, sd_c_hot, sd_c_cold, sd_ua, sd_z |
| `HX.PARALLEL_FLOW_TEMPERATURES_AT_U` | t_hot_in, t_cold_in, c_hot, c_cold, ua, z, sd_t_hot_in, sd_t_cold_in, sd_c_hot, sd_c_cold, sd_ua, sd_z |
| `HX.EFFECTIVENESS_U` | arrangement, shell_passes, ntu, cr, sd_ntu, sd_cr |
| `HX.RATE_U` | arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua, sd_t_hot_in, sd_t_cold_in, sd_c_hot, sd_c_cold, sd_ua |
| `HX.NTU_U` | arrangement, shell_passes, effectiveness, cr, sd_effectiveness, sd_cr |
| `HX.SIZE_UA_U` | arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty, sd_t_hot_in, sd_t_cold_in, sd_c_hot, sd_c_cold, sd_duty |
| `HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR_U` | p, r, sd_p, sd_r |
| `HX.SHELL_F_P_U` | ntu1, r, sd_ntu1, sd_r |
| `HX.SHELL_F_NTU1_U` | p, r, sd_p, sd_r |
| `HX.SHELL_F_CORRECTION_FACTOR_U` | p, r, sd_p, sd_r |
| `HX.SHELL_J_P_U` | ntu1, r, sd_ntu1, sd_r |
| `HX.SHELL_J_NTU1_U` | p, r, sd_p, sd_r |
| `HX.SHELL_J_CORRECTION_FACTOR_U` | p, r, sd_p, sd_r |
| `HX.SHELL_X_P_U` | ntu1, r, sd_ntu1, sd_r |
| `HX.SHELL_X_NTU1_U` | p, r, sd_p, sd_r |
| `HX.SHELL_X_CORRECTION_FACTOR_U` | p, r, sd_p, sd_r |
| `HX.SHELL_J2_P_U` | ntu1, r, sd_ntu1, sd_r |
| `HX.SHELL_J2_NTU1_U` | p, r, sd_p, sd_r |
| `HX.SHELL_J2_CORRECTION_FACTOR_U` | p, r, sd_p, sd_r |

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

## Number types

All inputs and results are double-precision numbers (JavaScript numbers and Rust `f64`). There is no single-precision function in Excel. Whole-number arguments (codes and counts) must be exact whole numbers in range. All real inputs must be finite.

## Accuracy

The add-in does not calculate a formula again: it calls the WebAssembly module, which is built from the Rust core. For equal inputs, the results have the same bits as the Rust results.

The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, in double and single precision where the reference rows cover both. A function with no reference rows is not in it. One reference route uses mpmath at 70 digits. A second route compares with numpy and scipy double values. The report gives the largest error of each entry, in units of the machine epsilon multiplied by the row scale. These numbers come from fixed test rows. They are not a bound for all inputs.

## Release notes

- Excel has no release in a store or a package registry. Build the add-ins from a checkout (see Install).
- The add-ins follow the library version 0.1.1.
- The library has these registry releases: Rust 0.1.1 and 0.1.0 (2026-12-08), Python 0.1.1 (2026-12-11), JavaScript and TypeScript 0.1.1 (2026-12-12).

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

## Technical notes

### Status

The private Office.js add-in in `excel/` exposes the WebAssembly wrapper in namespace `HX`.
Nothing is published to AppSource or npm. The XLL chain follows this Office.js chain.

### How it works

The shared runtime page `excel/src/functions.html` loads Office.js and `register.js`,
compiled from `excel/src/register.ts`. After Office is ready, it loads wasm, calls
`setEngine`, installs the Excel error factory and associates every function id.
Wrappers in `excel/src/functions.ts` call wasm `f64` members, turn multiple results
into one-row matrices and map errors for Excel.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the wrappers' JSDoc; `functions-json --check` detects metadata drift.
The manifest names that metadata, the script, the page and namespace `HX`.
The add-in build compiles erasable TypeScript and copies the runtime resources,
JavaScript wrapper and wasm binary into the destination tree.

The [WebAssembly module](wasm.md) calls Rust through the C ABI; Rust uses `libm`
for transcendental operations. Results retain Rust `f64` bits until Excel formats them.
Use one module instance per thread; finish reading each result before another call.

### Lint and tests

Install development tools outside the checkout (owner setup, not a gate step):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` selects an alternative host-tool prefix for the gate and ESLint.
These are host development tools. The gate never runs `npm install`.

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

A successful offline gate ends with `GATE GREEN`; Excel is not needed.
Fixture replay checks all 37 double-precision functions against native results;
runtime tests check associations and Excel errors. `excel/tests/docs.test.ts`
compares example output line by line (naming a changed line), checks the source
block against its file, and verifies every metadata id appears in the table.

Lint exceptions, if needed, must name a rule and give a reason on the preceding
line: `// eslint-disable-next-line <rule> -- <reason>`.
Keep TypeScript erasable and Prettier clean.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
