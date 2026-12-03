# C library

`capi/` is a thin C boundary over the Rust crate. It has no formulas of its own:
each result has the bits of the corresponding Rust result at the same precision.
The calculation layer has no state and allocates nothing. The Rust crate forbids
unsafe code; `capi/` uses unsafe code only at the C boundary. It is not published.

## Build and link

From the repository root, build the static and shared libraries:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

Include `ricemath_hx.h` in a C99 program. On Linux, link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_ht_hx_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the Rust target installed, build a no_std static library:

```sh
cargo rustc --release -p ricemath-ht-hx-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The artifact is `target/thumbv7em-none-eabihf/release/libricemath_ht_hx_capi.a`.
Its panic handler loops. Firmware links one Rust static library, which supplies
that handler; use the target's linker and runtime for the final firmware image.

The header [capi/include/ricemath_hx.h](../capi/include/ricemath_hx.h) is generated
from the C boundary declarations. Regenerate it with:

```sh
python3 -I tools/gen_capi.py
```

The gate checks that it matches the generator, checks C lint, and runs the C tests.

## Names, arguments and units

`rm_hx_<function>` takes `double` (Rust f64); append `_f32` for `float` (Rust f32).
Arguments follow the Rust function's order. An arrangement is an `int32_t` code,
followed by its separate `uint32_t shell_passes` argument. Each fallible function
returns an `int32_t` status and ends with `out`, then `detail`.
`rm_hx_error_kind`, `rm_hx_error_kind_name` and `rm_hx_version` cannot fail and
have neither of those output arguments. Shell pass counts are `uint32_t`.
For dispatch functions, `shell_passes` is used only for shell-and-tube; pass 0 otherwise.

The library is unit-neutral. Give all temperatures in one unit and capacity
rates, `ua` (UA) and duty in one consistent set, for example degrees C, W/K,
W/K and W. NTU, `cr` (Cmin/Cmax), effectiveness, `p`, `r` and correction factor F
are dimensionless. A temperature difference uses the temperature unit's scale.

The table lists all 37 functions by Rust module. Names omit `rm_hx_`; every row
also has an `_f32` version. Arguments omit the final `out, detail` pointers.

| Module | Function | Arguments in order | Result unit |
|---|---|---|---|
| flow | `counterflow_effectiveness` | `ntu, cr` | dimensionless |
| flow | `parallel_flow_effectiveness` | `ntu, cr` | dimensionless |
| flow | `phase_change_effectiveness` | `ntu` | dimensionless |
| flow_inverse | `counterflow_ntu` | `effectiveness, cr` | dimensionless |
| flow_inverse | `parallel_flow_ntu` | `effectiveness, cr` | dimensionless |
| flow_inverse | `phase_change_ntu` | `effectiveness` | dimensionless |
| shell_tube | `shell_tube_effectiveness` | `ntu, cr, shell_passes` | dimensionless |
| shell_tube | `shell_tube_ntu` | `effectiveness, cr, shell_passes` | dimensionless |
| crossflow_unmixed | `crossflow_unmixed_effectiveness` | `ntu, cr` | dimensionless |
| crossflow_inverse | `crossflow_unmixed_ntu` | `effectiveness, cr` | dimensionless |
| crossflow_mixed | `crossflow_cmax_mixed_effectiveness` | `ntu, cr` | dimensionless |
| crossflow_mixed | `crossflow_cmin_mixed_effectiveness` | `ntu, cr` | dimensionless |
| crossflow_mixed | `crossflow_both_mixed_effectiveness` | `ntu, cr` | dimensionless |
| crossflow_mixed | `crossflow_cmax_mixed_ntu` | `effectiveness, cr` | dimensionless |
| crossflow_mixed | `crossflow_cmin_mixed_ntu` | `effectiveness, cr` | dimensionless |
| crossflow_mixed | `crossflow_both_mixed_peak` | `cr` | NTU and effectiveness |
| crossflow_mixed | `crossflow_both_mixed_ntu` | `effectiveness, cr` | dimensionless |
| crossflow_unmixed | `crossflow_unmixed_effectiveness_approx` | `ntu, cr` | dimensionless |
| correction | `correction_factor` | `arrangement, shell_passes, p, r` | dimensionless |
| lmtd | `log_mean_temperature_difference` | `dt_a, dt_b` | temperature difference |
| lmtd | `counterflow_lmtd` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | temperature difference |
| lmtd | `parallel_flow_lmtd` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | temperature difference |
| correction | `shell_tube_correction_factor` | `p, r, shell_passes` | dimensionless |
| correction | `shell_tube_max_p` | `r, shell_passes` | dimensionless |
| rating | `effectiveness` | `arrangement, shell_passes, ntu, cr` | dimensionless |
| rating | `rate` | `arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua` | duty and outlet temperatures |

| lmtd | `p_and_r` | `t_in, t_out, t_other_in, t_other_out` | two ordered values |
| lmtd | `mean_temperature_difference` | `arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out` | temperature or conductance |
| lmtd | `ua_from_temperatures` | `arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty` | temperature or conductance |
| shell_tube | `series_counterflow_effectiveness` | `unit_effectiveness, cr, units` | dimensionless |
| shell_tube | `series_counterflow_unit_effectiveness` | `effectiveness, cr, units` | dimensionless |
| shell_tube | `series_parallel_effectiveness` | `unit_effectiveness, cr, units` | dimensionless |
| shell_tube | `series_parallel_unit_effectiveness` | `effectiveness, cr, units` | dimensionless |
| flow | `counterflow_effectiveness` | `ntu, cr` | temperature or conductance |
| flow | `counterflow_temperatures_at` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | two ordered values |
| flow | `parallel_flow_temperatures_at` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | two ordered values |
| rating | `effectiveness` | `arrangement, shell_passes, ntu, cr` | dimensionless |
| rating | `ntu` | `arrangement, shell_passes, effectiveness, cr` | dimensionless |
| rating | `size_ua` | `arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty` | dimensionless |

Pair results write `rm_hx_pair` (`first`, `second`, both doubles), or
`rm_hx_pair_f32` (floats). `p_and_r` returns P then R; temperature profiles
return hot then cold temperature at position `z` in [0,1].

`crossflow_both_mixed_peak` writes `rm_hx_peak` (two doubles: `ntu`, then
`effectiveness`); its `_f32` twin writes `rm_hx_peak_f32` (two floats).
The inverse chooses the rising branch below this peak. The approximation uses
the empirical unmixed relation. The correction dispatcher uses the arrangement
codes below, including a separate shell count used only for shell-and-tube.

`rate` writes an `rm_hx_rating`, with these fields in order:

```c
typedef struct rm_hx_rating {
    double duty;
    double t_hot_out;
    double t_cold_out;
} rm_hx_rating;
```

`rm_hx_rating_f32` has the same fields as `float`. The structs occupy 24 and 12
bytes respectively, with fields at offsets 0/8/16 and 0/4/8. Duty uses capacity
rate times temperature difference; outlets use the inlet temperature unit.

| Arrangement macro | Code |
|---|---|
| `RM_HX_ARRANGEMENT_COUNTERFLOW` | 0 |
| `RM_HX_ARRANGEMENT_PARALLEL_FLOW` | 1 |
| `RM_HX_ARRANGEMENT_SHELL_TUBE` | 2 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED` | 3 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED` | 4 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED` | 5 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED` | 6 |

## Status and ownership

Status 0 means success. Otherwise the code is
`kind + 256 * (position + 1)` for a named argument at zero-based C argument
`position`, or the kind alone when no argument is named. Decode the position
only for a code carrying one: `code / 256 - 1`.

| Kind | Macro | Name | Meaning |
|---|---|---|---|
| 0 | `RM_HX_OK` | `ok` | Success |
| 1 | `RM_HX_INVALID_INPUT` | `invalid_input` | Input outside its domain |
| 2 | `RM_HX_NO_VALUE` | `no_value` | No finite result exists |
| 3 | `RM_HX_NO_CONVERGENCE` | `no_convergence` | Solver did not converge |
| 4 | `RM_HX_NULL_POINTER` | `null_pointer` | Null output pointer |
| 5 | `RM_HX_PANIC` | `panic` | Internal panic |
| 6 | `RM_HX_UNKNOWN_ERROR` | `unknown_error` | Unrecognized core error |

`rm_hx_error_kind(code)` returns the low byte, `code & 255`.
`rm_hx_error_kind_name(code)` returns the table's name (or `unknown` for an
unrecognized kind). `rm_hx_version()` returns the core version string.
Both string functions return static NUL-terminated strings: do not free them.
These codes and names are stable for bindings, including .NET, Java, Perl and Ada.

A successful call writes `*out`; any error leaves it unchanged. Null `out` is
checked before the calculation and returns kind 4 with the pointer's C argument
position. All non-null output pointers must be aligned, writable and exclusively
accessible for the call. The std build catches an unwinding core panic and
returns kind 5; the no_std firmware panic handler loops instead.
Calls may run concurrently: there is no stored error, lock or shared mutable state.

## Caller-owned error detail

Every fallible function takes an optional `rm_hx_error_detail *detail` last.
`NULL` is allowed and requests no details. Otherwise the call writes the struct
once, without reading its old contents; success writes all zero. Use one aligned,
writable struct per call in progress, with no overlap with another argument.
The library does not check overlap. A struct may be reused after its call returns.

The layout is 208 bytes on every target, with these byte offsets:

| Field | C type | Offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

`code` equals the returned status. `field` is the core input name, empty when
none is named; the code carries the C argument position. `reason` is the core
reason, or the fixed text `the pointer is null` for a null output and
`the library had an internal error` for a caught panic. The text arrays contain
NUL-terminated UTF-8, truncated at a character boundary if necessary.

A numeric field is valid only when its corresponding `set` bit is present:

| Bit macro | Value | Valid field |
|---|---|---|
| `RM_HX_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_HX_DETAIL_FOUND` | 2 | `found` |
| `RM_HX_DETAIL_INDEX` | 4 | `index` |
| `RM_HX_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_HX_DETAIL_FOUND_VALUE` | 16 | `found_value` |

No heat-exchanger error supplies a number in this version: `set` is always 0
and all numeric detail fields except `code` are zero.

## Example

The C99 program is [capi/examples/example.c](../capi/examples/example.c).
It passes `NULL` for optional details on value calls and supplies a local detail
struct for an invalid NTU. The gate compiles it against both static and shared
libraries and compares both outputs with this block.

<!-- expected output of capi/examples/example.c -->
```text
counterflow effectiveness: 0.774600326439436
counterflow NTU: 2
shell tube effectiveness: 0.752227200587695
crossflow unmixed effectiveness: 0.732409252482148
counterflow LMTD: 60
shell tube correction factor: 0.938659599694142
rating: 110.568446559678 44.7157767201609 56.8561488532261
counterflow effectiveness f32: 0.7746
error: code=257 kind=1 name=invalid_input position=0 field=ntu reason=must be finite and at least 0
```
