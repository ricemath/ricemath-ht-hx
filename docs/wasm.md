# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` (crate `ricemath-ht-hx-wasm`, not published) builds a WebAssembly module with a
plain C ABI. It has no import and no formula: each call goes to the core functions through the error code
logic of the C library `capi/`. Build:

```
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-ht-hx-wasm
```

## Status

| Part | Content | State |
|---|---|---|
| 1 | Module `wasm/`, 37 numbered calls, this document | done |
| 2 | JavaScript wrapper | not started |
| 3 | Gate step: types check and fixture replay | not started |
| 4 | Document and example | not started |

## Module ABI

All numbers are f64 in memory. An address is an `i32`/`u32` offset into the module memory. The state is one
argument list, one result list and one error record; a call replaces the result list and the error record.

Exports:

| Export | Meaning |
|---|---|
| `rm_hx_wasm_args(count) -> u32` | Sets the argument list to `count` zeros and returns its address (0 above 16777216). |
| `rm_hx_wasm_call(function) -> i32` | Calls function number `function` in f64; returns the status. |
| `rm_hx_wasm_call_f32(function) -> i32` | The same, but each float argument is rounded to f32 first; results are f32 values as f64. |
| `rm_hx_wasm_result_ptr() -> u32`, `rm_hx_wasm_result_len() -> u32` | Address and length (in values) of the result list. Empty after an error. |
| `rm_hx_wasm_error_ptr() -> u32` | Address of the error record of the last call. |
| `rm_hx_wasm_function_count() -> u32` | 37. |
| `rm_hx_wasm_function_name(function) -> u32` | Address of a nul-terminated name; 0 for an unknown number. |
| `rm_hx_wasm_status_name(status) -> u32` | Address of a nul-terminated status name (`ok`, `invalid_input`, `no_value`, `no_convergence`, `bad_call`, ...). |
| `rm_hx_wasm_version() -> u32` | Address of the nul-terminated version text. |

Call order: `rm_hx_wasm_args(n)`, write the `n` values at the address (read the address again after any call
that may grow memory), call, then read the status, the result list and, if the status is not 0, the error
record. A value that is an integer (arrangement code, shell passes, units) is written as an f64 with an
integer value. Arrangement codes are those of `docs/c-api.md` (0 to 6).

Status: 0 is success. Otherwise it is the C code of the core error (`kind + 256 * (argument position + 1)`;
the position counts in the argument list of the function, from 1; see `docs/c-api.md`), or
`RM_HX_WASM_BAD_CALL = 100` for an unknown function number, a wrong argument count, a list above 16777216
values, or an integer argument that is not a whole number in the range of u32.

Error record: the `RmHxErrorDetail` struct of the C library (`docs/c-api.md`), `repr(C)` in wasm32 layout:
`code: i32` (offset 0), `set: u32` (4), `expected: u64` (8), `found: u64` (16), `index: u64` (24),
`expected_value: f64` (32), `found_value: f64` (40), `field: [u8; 32]` (48), `reason: [u8; 128]` (80);
size 208. A success writes all zero. For status 100, `code` is 100 and `reason` holds the text.

Function numbers (argument lists in order; `a` is the arrangement code and `n` is the shell passes, both
first, as in the C library). Results: one value, except where shown.

| No | Function | Arguments | Results |
|---|---|---|---|
| 0 | `crossflow_cmax_mixed_effectiveness` | ntu, cr | 1 |
| 1 | `crossflow_cmin_mixed_effectiveness` | ntu, cr | 1 |
| 2 | `crossflow_both_mixed_effectiveness` | ntu, cr | 1 |
| 3 | `crossflow_cmax_mixed_ntu` | effectiveness, cr | 1 |
| 4 | `crossflow_cmin_mixed_ntu` | effectiveness, cr | 1 |
| 5 | `crossflow_both_mixed_peak` | cr | 2: ntu, effectiveness of the peak |
| 6 | `crossflow_both_mixed_ntu` | effectiveness, cr | 1 |
| 7 | `crossflow_unmixed_effectiveness` | ntu, cr | 1 |
| 8 | `crossflow_unmixed_effectiveness_approx` | ntu, cr | 1 |
| 9 | `crossflow_unmixed_ntu` | effectiveness, cr | 1 |
| 10 | `counterflow_ntu` | effectiveness, cr | 1 |
| 11 | `parallel_flow_ntu` | effectiveness, cr | 1 |
| 12 | `phase_change_ntu` | effectiveness | 1 |
| 13 | `shell_tube_correction_factor` | p, r, shell_passes | 1 |
| 14 | `shell_tube_max_p` | r, shell_passes | 1 |
| 15 | `correction_factor` | a, n, p, r | 1 |
| 16 | `log_mean_temperature_difference` | dt_a, dt_b | 1 |
| 17 | `counterflow_lmtd` | t_hot_in, t_hot_out, t_cold_in, t_cold_out | 1 |
| 18 | `parallel_flow_lmtd` | t_hot_in, t_hot_out, t_cold_in, t_cold_out | 1 |
| 19 | `p_and_r` | t_in, t_out, t_other_in, t_other_out | 2: p, r |
| 20 | `mean_temperature_difference` | a, n, t_hot_in, t_hot_out, t_cold_in, t_cold_out | 1 |
| 21 | `ua_from_temperatures` | a, n, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty | 1 |
| 22 | `shell_tube_effectiveness` | ntu, cr, shell_passes | 1 |
| 23 | `shell_tube_ntu` | effectiveness, cr, shell_passes | 1 |
| 24 | `series_counterflow_effectiveness` | unit_effectiveness, cr, units | 1 |
| 25 | `series_counterflow_unit_effectiveness` | effectiveness, cr, units | 1 |
| 26 | `series_parallel_effectiveness` | unit_effectiveness, cr, units | 1 |
| 27 | `series_parallel_unit_effectiveness` | effectiveness, cr, units | 1 |
| 28 | `counterflow_effectiveness` | ntu, cr | 1 |
| 29 | `parallel_flow_effectiveness` | ntu, cr | 1 |
| 30 | `phase_change_effectiveness` | ntu | 1 |
| 31 | `counterflow_temperatures_at` | t_hot_in, t_cold_in, c_hot, c_cold, ua, z | 2: hot, cold temperature |
| 32 | `parallel_flow_temperatures_at` | t_hot_in, t_cold_in, c_hot, c_cold, ua, z | 2: hot, cold temperature |
| 33 | `effectiveness` | a, n, ntu, cr | 1 |
| 34 | `rate` | a, n, t_hot_in, t_cold_in, c_hot, c_cold, ua | 3: duty, t_hot_out, t_cold_out |
| 35 | `ntu` | a, n, effectiveness, cr | 1 |
| 36 | `size_ua` | a, n, t_hot_in, t_cold_in, c_hot, c_cold, duty | 1 |

The numbers follow the order of the work rows of part 1, not the order of the export lines of `capi/`
(which has fewer functions). The numbers are fixed for release 0.1.
