# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-ht-hx-wasm`, not published) builds a WebAssembly module with a plain
C ABI. It has no import and no formula: each call goes to the core functions, with the error codes of `capi/`.
Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-ht-hx-wasm`

## Status

| Part | Content | State |
|---|---|---|
| 1 | Module `wasm/`, 37 numbered calls, this document | done |
| 2 | JavaScript wrapper | not started |
| 3 | Gate step: types check and fixture replay | not started |
| 4 | Document and example | not started |

## Module ABI

All numbers are f64 in memory; an address is a `u32` offset into the module memory. The state is one argument
list, one result list and one error record; a call replaces the result list and the error record.

| Export | Meaning |
|---|---|
| `rm_hx_wasm_args(count) -> u32` | Sets the argument list to `count` zeros; returns its address (0 above 16777216). |
| `rm_hx_wasm_call(function) -> i32` | Calls function number `function` in f64; returns the status. |
| `rm_hx_wasm_call_f32(function) -> i32` | The same, with each float argument rounded to f32 first. |
| `rm_hx_wasm_result_ptr() -> u32`, `rm_hx_wasm_result_len() -> u32` | Address and length (in values) of the result list; empty after an error. |
| `rm_hx_wasm_error_ptr() -> u32` | Address of the error record of the last call. |
| `rm_hx_wasm_function_count() -> u32` | 37. |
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
| 16 | `log_mean_temperature_difference` | dt_a, dt_b | 1 |
| 17-18 | `counterflow_lmtd`, `parallel_flow_lmtd` | t_hot_in, t_hot_out, t_cold_in, t_cold_out | 1 |
| 19 | `p_and_r` | t_in, t_out, t_other_in, t_other_out | 2: p, r |
| 20-21 | `mean_temperature_difference`, `ua_from_temperatures` | a, n, t_hot_in, t_hot_out, t_cold_in, t_cold_out[, duty] | 1 |
| 22 | `shell_tube_effectiveness` | ntu, cr, shell_passes | 1 |
| 23 | `shell_tube_ntu` | effectiveness, cr, shell_passes | 1 |
| 24, 26 | `series_counterflow_effectiveness`, `series_parallel_effectiveness` | unit_effectiveness, cr, units | 1 |
| 25, 27 | `series_counterflow_unit_effectiveness`, `series_parallel_unit_effectiveness` | effectiveness, cr, units | 1 |
| 28-29 | `counterflow_effectiveness`, `parallel_flow_effectiveness` | ntu, cr | 1 |
| 30 | `phase_change_effectiveness` | ntu | 1 |
| 31-32 | `counterflow_temperatures_at`, `parallel_flow_temperatures_at` | t_hot_in, t_cold_in, c_hot, c_cold, ua, z | 2: hot, cold |
| 33 | `effectiveness` | a, n, ntu, cr | 1 |
| 34 | `rate` | a, n, t_hot_in, t_cold_in, c_hot, c_cold, ua | 3: duty, t_hot_out, t_cold_out |
| 35 | `ntu` | a, n, effectiveness, cr | 1 |
| 36 | `size_ua` | a, n, t_hot_in, t_cold_in, c_hot, c_cold, duty | 1 |
