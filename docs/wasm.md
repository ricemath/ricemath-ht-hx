# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-ht-hx-wasm`) builds a WebAssembly module with a plain
C ABI. It has no import and no formula: each call goes to the core functions, with the error codes of `capi/`.
## Status

| Part | Content | State |
|---|---|---|
| 1 | Module `wasm/`, 50 numbered calls, this document | done |
| 2 | JavaScript wrapper `wasm/js/ht-hx.js`, declarations `wasm/js/ht-hx.d.ts`, `wasm/js/package.json` | done |
| 3 | Gate step, declaration check and native fixture replay | done |
| 4 | Document and example | done |

## Install from npm

```sh
npm install @ricemath/ht-hx
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/ht-hx.
The package is an ES module. It holds the `.wasm` file, and `load()` finds it.
To build the module from source, read the next section.

## Build

Run from the repository root. Installing the target is an owner step, if needed:

```sh
rustup target add wasm32-unknown-unknown
```

Build the private workspace member without network access:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-ht-hx-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm`.
The gate also copies it to `target/wasm/ht-hx.wasm` for its Node checks.

## Module ABI

All numbers are f64 in memory; an address is a `u32` offset. The state is one argument list, one result list and
one error record; a call replaces the result list and the error record.
| Export | Meaning |
|---|---|
| `rm_hx_wasm_args(count) -> u32` | Sets the argument list to `count` zeros; returns its address (0 above 16777216). |
| `rm_hx_wasm_call(function) -> i32` | Calls function number `function` in f64; returns the status. |
| `rm_hx_wasm_call_f32(function) -> i32` | The same, with each float argument rounded to f32 first. |
| `rm_hx_wasm_result_ptr() -> u32`, `rm_hx_wasm_result_len() -> u32` | Address and length (in values) of the result list; empty after an error. |
| `rm_hx_wasm_error_ptr() -> u32` | Address of the error record of the last call. |
| `rm_hx_wasm_function_count() -> u32` | 50. |
| `rm_hx_wasm_function_name(function) -> u32` | Address of a nul-terminated name; 0 for an unknown number. |
| `rm_hx_wasm_status_name(status) -> u32` | Address of a nul-terminated status name (`bad_call` for 100, else as `capi/`). |
| `rm_hx_wasm_version() -> u32` | Address of the nul-terminated version text. |

Call order: `rm_hx_wasm_args(n)`, write the `n` values at the address (read the address again after any call that
may grow memory), call, then read the status, the result list and, if the status is not 0, the error record. An
integer (arrangement code 0 to 6 as in `docs/c-api.md`, shell passes, units) is written as an f64 with an integer value.

Status: 0 is success; otherwise the C code of the core error (`kind + 256 * (argument position + 1)`, see
`docs/c-api.md`) or `RM_HX_WASM_BAD_CALL = 100` (unknown number, wrong count, list above 16777216 values, or an
integer argument that is not a whole number in the range of u32).

Error record: the `RmHxErrorDetail` struct of `capi/` in wasm32 layout: `code: i32` (0), `set: u32` (4),
`expected: u64` (8), `found: u64` (16), `index: u64` (24), `expected_value: f64` (32), `found_value: f64` (40),
`field: [u8; 32]` (48), `reason: [u8; 128]` (80); size 208. Success writes all zero; for status 100 `code` is 100
and `reason` holds the text.

Function numbers. `a, n` are the arrangement code and the shell passes (first, as in `capi/`). One result value,
except where shown. The numbers are fixed for release 0.1.

| No | Function | Arguments | Results |
|---|---|---|---|
| 0-2 | `crossflow_{cmax,cmin,both}_mixed_effectiveness` | ntu, cr | 1 |
| 3-4 | `crossflow_{cmax,cmin}_mixed_ntu` | effectiveness, cr | 1 |
| 5 | `crossflow_both_mixed_peak` | cr | 2: ntu, effectiveness |
| 6 | `crossflow_both_mixed_ntu` | effectiveness, cr | 1 |
| 7-8 | `crossflow_unmixed_effectiveness`, `crossflow_unmixed_effectiveness_approx` | ntu, cr | 1 |
| 9-11 | `crossflow_unmixed_ntu`, `counterflow_ntu`, `parallel_flow_ntu` | effectiveness, cr | 1 |
| 12 | `phase_change_ntu` | effectiveness | 1 |
| 13-14 | `shell_tube_correction_factor`, `shell_tube_max_p` | p, r, shell_passes; r, shell_passes | 1 |
| 15 | `correction_factor` | a, n, p, r | 1 |
| 16-18 | `log_mean_temperature_difference`, `counterflow_lmtd`, `parallel_flow_lmtd` | dt_a, dt_b; t_hot_in, t_hot_out, t_cold_in, t_cold_out | 1 |
| 19 | `p_and_r` | t_in, t_out, t_other_in, t_other_out | 2: p, r |
| 20-21 | `mean_temperature_difference`, `ua_from_temperatures` | a, n, t_hot_in, t_hot_out, t_cold_in, t_cold_out[, duty] | 1 |
| 22-23 | `shell_tube_effectiveness`, `shell_tube_ntu` | ntu or effectiveness, cr, shell_passes | 1 |
| 24-27 | `series_counterflow_{effectiveness,unit_effectiveness}`, `series_parallel_{effectiveness,unit_effectiveness}` | unit_effectiveness (24, 26) or effectiveness (25, 27), cr, units | 1 |
| 28-30 | `counterflow_effectiveness`, `parallel_flow_effectiveness`, `phase_change_effectiveness` | ntu, cr (30: ntu) | 1 |
| 31-32 | `counterflow_temperatures_at`, `parallel_flow_temperatures_at` | t_hot_in, t_cold_in, c_hot, c_cold, ua, z | 2: hot, cold |
| 33, 35 | `effectiveness`, `ntu` | a, n, ntu or effectiveness, cr | 1 |
| 34, 36 | `rate`, `size_ua` | a, n, t_hot_in, t_cold_in, c_hot, c_cold, ua (34) or duty (36) | 3: duty, t_hot_out, t_cold_out (34); 1 (36) |
| 37 | `crossflow_both_mixed_correction_factor` | p, r | 1 |
| 38-40 | `shell_f_p`, `shell_f_ntu1`, `shell_f_correction_factor` | ntu1, r (38); p, r (39, 40) | 1 |
| 41-43 | `shell_j_p`, `shell_j_ntu1`, `shell_j_correction_factor` | ntu1, r (41); p, r (42, 43) | 1 |
| 44-46 | `shell_x_p`, `shell_x_ntu1`, `shell_x_correction_factor` | ntu1, r (44); p, r (45, 46) | 1 |
| 47-49 | `shell_j2_p`, `shell_j2_ntu1`, `shell_j2_correction_factor` | ntu1, r (47); p, r (48, 49) | 1 |

## JavaScript wrapper

`wasm/js/ht-hx.js` is an ES module (Node 22 and browsers) with JSDoc types, no import and no network. It computes
nothing: every number comes from the module. A function number is found by its name in `functionNames`.
Hand-written declarations: `wasm/js/ht-hx.d.ts`. Package: `wasm/js/package.json` (`@ricemath/ht-hx`).

Exports:
- `STATUS`: frozen; the C kinds (`OK` 0, `INVALID_INPUT` 1, `NO_VALUE` 2, `NO_CONVERGENCE` 3, `NULL_POINTER` 4, `PANIC` 5,
  `UNKNOWN_ERROR` 6) and `BAD_CALL` 100.
- `HtHxError extends Error`: `status` (C code), `code` (status name), `input` (detail field), `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. With no argument, `load()`
  loads the file `ht-hx.wasm` next to `ht-hx.js` (the npm package holds it; `wasm/build-npm.sh` copies it there):
  `readFile` in Node, `fetch` in a browser. It returns a promise of exactly
  `version`, `exports`, `functionNames`, `f64` and `f32`.

Each of `f64` and `f32` has `call(name, args)` and one camelCase member per function, made from one table in the
module (member, function name, argument names). The arguments are positional, in the order of the table above. A
function with one result gives a number; a function with more gives a frozen object: `crossflowBothMixedPeak`
`{ntu, effectiveness}`, `pAndR` `{p, r}`, `counterflowTemperaturesAt` and `parallelFlowTemperaturesAt` `{hot, cold}`,
`rate` `{duty, t_hot_out, t_cold_out}`. The other members are the function names in camelCase
(`counterflow_effectiveness` is `counterflowEffectiveness`, `size_ua` is `sizeUa`). An error of the core throws
`HtHxError` with the C code in `status`; an unknown name in `call` throws status 100 and makes no call.

## Use from Node

Use Node 22. From an ES module in the repository root, read the built bytes and pass
those bytes to `load` (in the repository, `wasm/js/` holds no `.wasm` file until `wasm/build-npm.sh` runs):

```js
import { readFileSync } from 'node:fs';
import { load, HtHxError } from './wasm/js/ht-hx.js';

const m = await load(readFileSync('target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm'));
console.log(m.f64.counterflowEffectiveness(2, 0.5));
try {
  m.f64.counterflowEffectiveness(-1, 0.5);
} catch (e) {
  if (!(e instanceof HtHxError)) throw e;
  console.log(e.status, e.code, e.input, e.reason);
}
```

## Rules

- Use one instance per thread. Its argument list, result list and error record are
  mutable state shared by calls to that instance; finish reading one call before another.
- The WebAssembly import list is empty (`[]`); the wrapper instantiates with `{}`.
  The wrapper has no imports, dependencies or network calls. The Node example imports
  only `node:fs` and the local wrapper.
- JavaScript numbers and ABI storage are f64. Members of `f32` round each float input
  to f32 before calling the core and widen each f32 result to f64 for JavaScript.
  Integer arguments must be whole numbers in the u32 range.
- The argument list has a limit of 16,777,216 values. A request above that
  limit returns status 100 (`bad_call`), rather than truncating.
- A panic traps as a `WebAssembly.RuntimeError`; it is not caught as `HtHxError`.
- The `@ricemath/ht-hx` package is on npm. The workspace crate `ricemath-ht-hx-wasm` is a build-time module.

## Example

Run [wasm/js/example.mjs](../wasm/js/example.mjs) from the repository root, passing
its module path:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm
```

It calls five members from different modules, including an f32 calculation and a
rating with three results, then prints an invalid-input error with all four fields.
Every printed number comes from the module. With Node and the target installed,
the gate compares the output with this block:

<!-- expected output of wasm/js/example.mjs -->
```text
counterflow effectiveness: 0.7746003264394359
shell tube effectiveness f32: 0.7522271871566772
crossflow unmixed effectiveness: 0.7324092524821475
counterflow LMTD: 60
rating: 86.83497679034954 56.58251160482523 48.94499226344984
error: status=257 code=invalid_input input=ntu reason=must be finite and at least 0
```

## Uncertain inputs

Each function member also takes numbers with an uncertainty, under the same name. The plain signature is first; the
uncertain overload is after it in `wasm/js/ht-hx.d.ts`. An argument is a number or `{ value, stdDev }`; the two can be
mixed. The wrapper looks for a record only after the plain path has found that an argument is not a number, so plain
calls do not change: same return type, same error messages, same result bits.

| Plain call | Uncertain call |
|---|---|
| `m.f64.counterflowEffectiveness(2, 0.5)` gives `0.7746003264394359` | `m.f64.counterflowEffectiveness({ value: 2, stdDev: 0.01 }, 0.5)` gives `{ value, stdDev, gradient, warnings }` with the same `value` bits |

The inputs count as independent: this is next to the example because it is the usual error. The `stdDev` of the result
is the root of the sum of `(gradient[i] * stdDev[i])` squared. For linked inputs there are two ways. Give the
correlation matrix of the real inputs, in argument order, as a last argument: `{ correlation: [[1, 1], [1, 1]] }`.
Or take `gradient` and combine it with your own covariance: the variance is the sum over i and j of
`gradient[i] * gradient[j] * covariance[i][j]`.

- The result has `value`, `stdDev`, `gradient` (one slope for each real input) and `warnings`. A function with several
  results has one such object for each field, and `unavailable` and `warnings` for the call.
- An input within 2 standard deviations of its range limit gives a full result, a `near_limit` entry in `warnings` that
  names the input, and a call of `console.warn`.
- At a seam, a corner gives `stdDev = u + s` with the gradient scaled by `(u + s) / u` and the `near_limit` warning. A
  jump gives `null` for that output and a reason in `unavailable`; a function with no output left throws.
- A negative, infinite or NaN `stdDev` throws an error that names `std_dev`. An `Uncertain` object of the RiceMath
  uncertain library throws an error. `arrangement`, `shell_passes` and `units` are exact and cannot be records.
- Module exports: `rm_hx_wasm_call_u` and `rm_hx_wasm_call_u_f32` take the argument list
  `[corr_flag, whole numbers, values, std_devs, correlation]` (the correlation only when `corr_flag` is 1) and return
  `[values, std_devs, notes, gradient]`. They call the `_propagate` functions of the C library and have no formula.
- The functions `shell_f_*`, `shell_j_*`, `shell_x_*` and `crossflow_both_mixed_correction_factor` are not in the
  module; they have no uncertain form here.

Plain calls do not change.

## Tests and proof of equal bits

Run `nice -n 10 tools/gate.sh`. With Node and `wasm32-unknown-unknown` installed,
the WebAssembly step builds the release module, copies it to `target/wasm/ht-hx.wasm`,
checks declarations and replays every fixture row. Otherwise it prints `SKIPPED:`.
`wasm/tests/check-types.mjs` compares value exports with the declarations and matches
`Functions` (plus the inherited `call` member of `Precision`) against the loaded APIs.
It also checks that the package is private and has no dependencies.

`wasm/examples/fixture_results.rs` includes all 16 fixture files directly, calls the
native dispatcher in both precisions and checks each fixture's success or error kind
and input field. Its output has 10,082 `R` rows and a final `END 10082` line.
Each tab-separated row contains `R`, precision, function number, fixture path and
line number, comma-separated argument bits, comma-separated result bits (or `-`),
status, and detail field (or `-`). Each bit pattern is 16 lowercase hex digits of
an f64; f32 results are widened exactly as in the module ABI. Multi-result calls
emit every result, even when a fixture selects only one field.

`wasm/tests/replay.mjs` rejects module imports, replays those rows through `load`
and `call`, and compares every result bit (including NaN bits), status and detail
field. It requires the `END` count and coverage of all 50 functions in each precision,
then compares three named members with `call`. At most 20 row differences are printed.
Both scripts accept a module path as their first argument; replay accepts the native
result path as its second argument. Defaults are the paths produced by the gate.

## Explicit names in the original verification scope

The grouped function-number rows above expand to these names. Each also has an
f32 call through `f32.call(name, args)`; status and argument details use the C
mapping described under Module ABI.

- `crossflow_cmax_mixed_effectiveness`
- `crossflow_cmin_mixed_effectiveness`
- `crossflow_both_mixed_effectiveness`
- `crossflow_cmax_mixed_ntu`
- `crossflow_cmin_mixed_ntu`
- `crossflow_both_mixed_peak`
- `crossflow_both_mixed_ntu`
- `crossflow_unmixed_effectiveness`
- `crossflow_unmixed_effectiveness_approx`
- `crossflow_unmixed_ntu`
- `counterflow_ntu`
- `parallel_flow_ntu`
- `phase_change_ntu`
- `shell_tube_correction_factor`
- `shell_tube_max_p`
- `correction_factor`
- `log_mean_temperature_difference`
- `counterflow_lmtd`
- `parallel_flow_lmtd`
- `p_and_r`
- `mean_temperature_difference`
- `ua_from_temperatures`
- `shell_tube_effectiveness`
- `shell_tube_ntu`
- `series_counterflow_effectiveness`
- `series_counterflow_unit_effectiveness`
- `series_parallel_effectiveness`
- `series_parallel_unit_effectiveness`
- `counterflow_effectiveness`
- `parallel_flow_effectiveness`
- `phase_change_effectiveness`
- `counterflow_temperatures_at`
- `parallel_flow_temperatures_at`
- `effectiveness`
- `rate`
- `ntu`
- `size_ua`
