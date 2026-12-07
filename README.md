# ricemath-ht-hx

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 12:07:38 UTC
Development branch: `dev-001`
Commits main..dev-001: 94
Commits to the 500 close: 406

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 97 | 0 | 2 | 3 |

Last 10 merged tasks:
- None recorded.

In work now:
- `HX-SVERIF-FIX-R3-3-SUBNORMAL-CR`
- `HX-SVERIF-FIX-R3-4-STATEMENT-TEXT`
- `HX-SVERIF-FIX-R3-5-DOCUMENTATION-GAPS`

Last cycle close: none recorded.
<!-- factory-progress:end -->

Rust heat exchanger calculations for engineers and scientists: effectiveness-NTU, log mean temperature difference (LMTD), shell-and-tube correction factors, heat duty and outlet temperatures.

## What you can compute

- [Compute effectiveness from NTU](docs/guide/effectiveness-from-ntu.md) for counterflow, parallel flow and phase change.
- [Find NTU from effectiveness](docs/guide/ntu-from-effectiveness.md) to size an exchanger.
- [Compute shell-and-tube effectiveness](docs/guide/shell-and-tube-effectiveness.md) for N shells in counterflow series.
- [Compute crossflow effectiveness](docs/guide/crossflow-effectiveness.md) for unmixed, one-mixed and both-mixed streams.
- [Compute log mean temperature difference](docs/guide/log-mean-temperature-difference.md) from end differences or four end temperatures.
- [Compute the shell-and-tube LMTD correction factor](docs/guide/shell-and-tube-lmtd-correction-factor.md) from P and R.
- [Compute heat duty and outlet temperatures](docs/guide/heat-exchanger-duty-and-outlet-temperatures.md) from inlet conditions and UA.

Plate heat exchangers: plate correlations (Nusselt number and friction factor of chevron plates) are absent from release 0.1.
A plate exchanger in counterflow uses `counterflow_effectiveness` and `counterflow_ntu`; a plate exchanger in parallel flow uses `parallel_flow_effectiveness` and `parallel_flow_ntu`.

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation, or read the [API source](src/lib.rs).

## Install and compute a counterflow exchanger

Version 0.1.0 is not published on crates.io yet; `publish = false` remains set.
For now, add a local checkout to your Cargo dependencies (replace the path):

```toml
[dependencies]
ricemath-ht-hx = { path = "path/to/ricemath-ht-hx-rust" }
```

This example computes effectiveness, heat duty and outlet temperatures for balanced counterflow.
Its body runs in `tests/doc_examples.rs::readme_quick_start_block_1`.
Use it inside a function returning `Result<(), ricemath_ht_hx::Error>`.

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

## Find a function by quantity and arrangement

All 22 functions below are available at the crate root and return `Result<_, Error>`.
The crate is unit-neutral. The table uses W, W/K and degrees C or K as a consistent example.
Keep all temperatures in one unit and all heat rates and conductances in a consistent unit system.
Temperature differences in K have the same numeric value as differences in degrees C.

`Cmin` and `Cmax` are the smaller and larger heat capacity rates (`m cp`).
`NTU = UA / Cmin`, `Cr = Cmin / Cmax`, and `eps = Q / (Cmin (Th,in - Tc,in))`.
For correction factors, P is one stream's temperature change divided by the inlet temperature difference.
R is that stream's capacity rate divided by the other stream's capacity rate; R may exceed 1.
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

## Handle errors and choose a float type

Every function returns the non-exhaustive `Error` enum. Inputs are checked in argument order.

- `InvalidInput { name, reason }`: NaN, infinity or an input outside its domain. NTU must be nonnegative; Cr and eps must be in [0, 1]. Both-unmixed crossflow also requires NTU <= 1e6. Shell pass counts must be at least 1.
- `NoValue { reason }`: valid inputs have no finite result. Inverses reject unattainable effectiveness or an infinite-NTU boundary. LMTD from four temperatures rejects nonpositive end differences. Correction factors reject P at or above their limit. Overflowing results also return this error.
- `NoConvergence { reason }`: an iterative inverse fails its stopping rule within its iteration limit.

For the direct log mean, both end differences must be finite and positive; otherwise `InvalidInput` is returned.
For correction factors, P must be in [0, 1] and R must be finite and nonnegative.
For rating, inlet temperatures must be finite with hot >= cold, capacity rates must be finite and positive, and UA must be finite and nonnegative. Arrangement errors pass through.
See [the specifications](spec/) for each function's domain and [the error type](src/error.rs) for error details.

The sealed `Float` trait supports `f32` and `f64`. Choose the type with an input suffix such as `1.0_f32` or `1.0_f64`.
Each function doc states its f32 rule. Most functions compute in the caller's number type; `crossflow_cmin_mixed_ntu` (and `ntu` and `size_ua` for `CminMixed`) computes in `f64` near `Cr * w = 1` and rounds once to `f32`.
All transcendental math uses `libm`. The library allocates nothing and forbids unsafe code.
To use `no_std`, disable the default `std` feature on the dependency:

```toml
ricemath-ht-hx = { path = "path/to/ricemath-ht-hx-rust", default-features = false }
```

## Understand accuracy and validation

The [validation report](docs/validation-report.json) has 44 entries: 22 functions for each of f64 and f32.
It records 3,107 f64 rows (318 error rows, 2,734 X rows) and 3,017 f32 rows (328 error rows, 2,638 X rows).
Route O uses mpmath at 70 digits; independent route S calculations check the oracle where available, with coverage limits in [PLAN.md](PLAN.md).
Route X compares numpy/scipy float64 values; route P tests bounds, limits, inverse round trips and energy balance separately.
`worst` is the largest route O value of `error / (machine epsilon * row scale)`; the maximum reported is 16.5, not a relative-error percentage. Each fixture row sets its own tolerance factor.
These are fixture checks, not a universal accuracy bound; printed tables and an independent heat-exchanger package have not been compared.

## C library

The C library `capi/` exposes every function to C with the bits of the Rust result,
a generated header and a no_std static library; see [docs/c-api.md](docs/c-api.md).
It uses `unsafe` only at the C boundary, while the Rust crate has no unsafe code.
The C library is not published.

A pure Go port of every function is in `go/` (package `hthx`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).
The Perl binding `Math::RiceMath::HtHx` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md). It is not on CPAN.
- The MATLAB/Octave functions `ricemath.hthx` call the C library through one MEX gateway; see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md)
- [Excel XLL](docs/excel-xll.md)

## JavaScript and WebAssembly

The private WebAssembly module and JavaScript wrapper expose every function in f64 and f32 and are not published.
See [docs/wasm.md](docs/wasm.md) for build commands, Node usage, calling rules and an example whose output the gate checks.

## Python

The `pyrmhthx` package in `python/` uses standard-library ctypes to call the C library.
Its PyPI package is `pyrmhthx` (platform wheels with the C library inside). See [docs/python.md](docs/python.md) for setup, API and a checked example.

## Citations and licence

The [specifications](spec/) record these citations and read states:

- The effectiveness-NTU and LMTD relations of two-stream heat exchangers: `read: none`, locator `missing`.
- R. K. Shah and D. P. Sekulic, *Fundamentals of Heat Exchanger Design*: `read: none`, locator `missing`. No book text or tables were read for these formulas.
- numpy 2.3.5 and scipy 1.16.3 (BSD-3-Clause): `read: none`, reference values only; source code was not read.

mpmath 1.3.0 (BSD-3-Clause) supplies oracle values. [Provenance](PROVENANCE.md) records permitted sources and their use; [NOTICE](NOTICE) records third-party material, including the `libm` dependency.
The plan also names `ht` (MIT); it was not read, copied or used as a validation route.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](Cargo.toml).
See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE) and [NOTICE](NOTICE).
