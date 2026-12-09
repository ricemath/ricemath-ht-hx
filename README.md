# ricemath-ht-hx

`ricemath-ht-hx` calculates two-stream heat exchangers in Rust.
It is for engineers and scientists who design or rate an exchanger.
It uses the effectiveness-NTU method and the log mean temperature difference (LMTD) method.
It also gives shell-and-tube correction factors, heat duty and outlet temperatures.

- `no_std`: disable the default `std` feature.
- No allocation.
- No unsafe code (`#![forbid(unsafe_code)]`).
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental math uses `libm`.
- One dependency: `libm`.

## Install

```sh
cargo add ricemath-ht-hx
```

Or add this line to the `[dependencies]` of your Cargo.toml:

```toml
ricemath-ht-hx = "0.1"
```

For `no_std`, set `default-features = false`:

```toml
ricemath-ht-hx = { version = "0.1", default-features = false }
```

## Example

This example calculates effectiveness, heat duty and outlet temperatures for balanced counterflow.
Put it in a function that returns `Result<(), ricemath_ht_hx::Error>`.

```rust
use ricemath_ht_hx::{Arrangement, counterflow_effectiveness, rate};
let ntu = 1.0_f64; // UA / Cmin, dimensionless.
let cr = 1.0_f64; // Cmin / Cmax, dimensionless.
let eps = counterflow_effectiveness(ntu, cr)?;
assert_eq!(eps, 0.5);
// Inlets in degrees C; capacity rates and UA in W/K.
let rated = rate(Arrangement::Counterflow, 100.0, 20.0, 2.0, 2.0, 2.0)?;
assert_eq!(rated.duty, 80.0); // W.
assert_eq!((rated.t_hot_out, rated.t_cold_out), (60.0, 60.0)); // degrees C.
Ok(())
```

## What you can calculate

- [Effectiveness from NTU](docs/guide/effectiveness-from-ntu.md) for counterflow, parallel flow and phase change.
- [NTU from effectiveness](docs/guide/ntu-from-effectiveness.md) to size an exchanger.
- [Shell-and-tube effectiveness](docs/guide/shell-and-tube-effectiveness.md) for N shells in counterflow series.
- [Crossflow effectiveness](docs/guide/crossflow-effectiveness.md) for unmixed, one-mixed and both-mixed streams.
- [Log mean temperature difference](docs/guide/log-mean-temperature-difference.md) from end differences or four end temperatures.
- [Shell-and-tube LMTD correction factor](docs/guide/shell-and-tube-lmtd-correction-factor.md) from P and R.
- [Heat duty and outlet temperatures](docs/guide/heat-exchanger-duty-and-outlet-temperatures.md) from inlet conditions and UA.

Release 0.1 has no plate correlations (Nusselt number and friction factor of chevron plates): they are absent.
For a plate exchanger in counterflow, use `counterflow_effectiveness` and `counterflow_ntu`; for a plate exchanger in parallel flow, use `parallel_flow_effectiveness` and `parallel_flow_ntu`.

The [guide index and “Which function do I need?” map](docs/guide/index.md) helps you choose a calculation.
The [API source](src/lib.rs) has the full documentation.

## Functions

All 22 functions are at the crate root. Each returns `Result<_, Error>`.
The crate has no units. The table uses W, W/K and degrees C or K as a consistent example.
Use one unit for all temperatures. Use one consistent unit system for heat rates and conductances.
A temperature difference in K has the same value as a difference in degrees C.

`Cmin` and `Cmax` are the smaller and the larger heat capacity rate (`m cp`).
`NTU = UA / Cmin`, `Cr = Cmin / Cmax`, and `eps = Q / (Cmin (Th,in - Tc,in))`.
For a correction factor, P is the temperature change of one stream divided by the inlet temperature difference.
R is the capacity rate of that stream divided by the capacity rate of the other stream. R can be more than 1.
NTU, Cr, eps, P, R and F are dimensionless.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `shell_tube_correction_factor` | Correction factor F (dimensionless) | P, R (dimensionless); shell_passes (count) | N shells in counterflow series; Q = UA F LMTD_counterflow. |
| `shell_tube_max_p` | Limiting P (dimensionless) | R (dimensionless); shell_passes (count) | Upper P boundary for the correction factor. |
| `crossflow_unmixed_ntu` | NTU (dimensionless) | eps, Cr (dimensionless) | Both streams unmixed; bounded numerical inverse. |
| `crossflow_both_mixed_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless) | Both streams mixed; has a maximum in NTU, so no inverse is provided. |
| `crossflow_cmax_mixed_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless) | Stream with larger capacity rate is mixed. |
| `crossflow_cmax_mixed_ntu` | NTU (dimensionless) | eps, Cr (dimensionless) | Inverse for the Cmax-mixed arrangement. |
| `crossflow_cmin_mixed_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless) | Stream with smaller capacity rate is mixed. |
| `crossflow_cmin_mixed_ntu` | NTU (dimensionless) | eps, Cr (dimensionless) | Inverse for the Cmin-mixed arrangement. |
| `crossflow_unmixed_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless) | Exact series; NTU must not exceed 1e6. |
| `counterflow_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless) | Opposing flow directions; handles Cr = 1. |
| `parallel_flow_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless) | Same flow direction; limiting eps = 1 / (1 + Cr). |
| `phase_change_effectiveness` | eps (dimensionless) | NTU (dimensionless) | Cr = 0: condenser or evaporator. |
| `counterflow_ntu` | NTU (dimensionless) | eps, Cr (dimensionless) | Counterflow inverse; eps must be below 1. |
| `parallel_flow_ntu` | NTU (dimensionless) | eps, Cr (dimensionless) | Parallel-flow inverse; eps must be below 1 / (1 + Cr). |
| `phase_change_ntu` | NTU (dimensionless) | eps (dimensionless) | Cr = 0 inverse; eps must be below 1. |
| `counterflow_lmtd` | LMTD (K) | t_hot_in, t_hot_out, t_cold_in, t_cold_out (degrees C or K) | Uses opposing end temperature differences. |
| `log_mean_temperature_difference` | LMTD (K) | dt_a, dt_b (K) | Log mean of two positive end differences; equal differences are supported. |
| `parallel_flow_lmtd` | LMTD (K) | t_hot_in, t_hot_out, t_cold_in, t_cold_out (degrees C or K) | Uses inlet and outlet temperature differences. |
| `effectiveness` | eps (dimensionless) | Arrangement; NTU, Cr (dimensionless) | Dispatches to the selected arrangement. |
| `rate` | Rating: duty (W), t_hot_out and t_cold_out (degrees C or K) | Arrangement; inlet temperatures (degrees C or K); c_hot, c_cold, ua (W/K) | Energy balance from inlet conditions and UA. |
| `shell_tube_effectiveness` | eps (dimensionless) | NTU, Cr (dimensionless); shell_passes (count) | N shells in counterflow series; each has 1 shell pass and 2, 4, ... tube passes. |
| `shell_tube_ntu` | NTU (dimensionless) | eps, Cr (dimensionless); shell_passes (count) | Inverse of the N-shell relation; target must be below its limit. |

## Errors and number types

Every function returns the non-exhaustive `Error` enum. The functions check the inputs in argument order.

- `InvalidInput { name, reason }`: NaN, infinity or an input outside its domain. NTU must be nonnegative. Cr and eps must be in [0, 1]. Both-unmixed crossflow also requires NTU <= 1e6. The number of shell passes must be at least 1.
- `NoValue { reason }`: the inputs are valid, but no finite result exists. An inverse rejects an effectiveness that it cannot reach or an infinite-NTU boundary. LMTD from four temperatures rejects end differences that are not positive. A correction factor rejects P at or above its limit. A result that overflows also gives this error.
- `NoConvergence { reason }`: an iterative inverse does not meet its stopping rule within its iteration limit.

For the direct log mean, both end differences must be finite and positive. If not, the function returns `InvalidInput`.
For a correction factor, P must be in [0, 1], and R must be finite and nonnegative.
For rating, the inlet temperatures must be finite, with hot >= cold. The capacity rates must be finite and positive. UA must be finite and nonnegative. Errors of the arrangement pass through.
The [specifications](spec/) give the domain of each function. [The error type](src/error.rs) gives the error details.

The sealed `Float` trait supports `f32` and `f64`. Select the type with an input suffix, for example `1.0_f32` or `1.0_f64`.
The doc of each function gives its f32 rule. Most functions calculate in the number type of the caller.
Near `Cr * w = 1`, `crossflow_cmin_mixed_ntu` (and `ntu` and `size_ua` for `CminMixed`) calculates in `f64` and rounds once to `f32`.

## Accuracy and validation

The [validation report](docs/validation-report.json) has 44 entries: 22 functions, each for f64 and f32.
It records 3,107 f64 rows (318 error rows, 2,734 X rows) and 3,017 f32 rows (328 error rows, 2,638 X rows).
Route O uses mpmath at 70 digits. Independent route S calculations check the oracle where they are available. [PLAN.md](PLAN.md) gives the coverage limits.
Route X compares with numpy/scipy float64 values. Route P tests bounds, limits, inverse round trips and energy balance separately.
`worst` is the largest route O value of `error / (machine epsilon * row scale)`. The maximum in the report is 16.5. It is not a relative error in percent. Each fixture row sets its own tolerance factor.
These numbers are fixture checks, not a universal accuracy bound. No comparison with printed tables or with an independent heat-exchanger package was made.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (package `pyrmathhthx`, in `python/`). Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over this crate for C (`capi/`: a generated header and a no_std static library). Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over this crate for WebAssembly and JavaScript (`wasm/`, f64 and f32). Status: complete. Install the JavaScript package from npm with `npm install @ricemath/ht-hx` (Node 22 or later). See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (package `hthx` in `go/`, standard library only, `float32` and `float64`). Status: complete, not yet published. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::HtHx` in `perl/`, with FFI::Platypus). Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the WebAssembly module for Excel (an Office.js add-in in `excel/`). Status: complete, not yet published. See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for Excel (an XLL add-in in `excel-xll/`, 64-bit Excel for Windows only). Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave (functions `ricemath.hthx` in `matlab/`, through one MEX gateway). Status: complete, not yet published. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record these citations and read states:

- The effectiveness-NTU and LMTD relations of two-stream heat exchangers: `read: none`, locator `missing`.
- R. K. Shah and D. P. Sekulic, *Fundamentals of Heat Exchanger Design*: `read: none`, locator `missing`. No book text or tables were read for these formulas.
- numpy 2.3.5 and scipy 1.16.3 (BSD-3-Clause): `read: none`, reference values only; source code was not read.

mpmath 1.3.0 (BSD-3-Clause) supplies oracle values. [Provenance](PROVENANCE.md) records permitted sources and their use; [NOTICE](NOTICE) records third-party material, including the `libm` dependency.
The plan also names `ht` (MIT); it was not read, copied or used as a validation route.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).
