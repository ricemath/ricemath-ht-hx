# PLAN: ricemath-ht-hx

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes. Nothing is on crates.io
yet (`publish = false`). A row key is written here by its tail (the service adds the project prefix
`HX-`). Plan source: the owner's `ricemathplan` directory
(domains/build-heat-building-physics.md row BUILD-2; 08-owner-decisions.md; 14-citations-and-validation.md).

## Scope of release 0.1

Two-stream heat exchangers, for `f32` and `f64`:

- Effectiveness from NTU and the capacity rate ratio `Cr`, and NTU from the effectiveness, for:
  counterflow (with `Cr = 1` as its own branch), parallel flow, `Cr = 0` (a condenser or an evaporator),
  shell-and-tube with `N` shells in counterflow series (each 1 shell pass and 2, 4, ... tube passes),
  crossflow with both fluids unmixed (the exact series), crossflow with the `Cmax` or the `Cmin` stream
  mixed, and crossflow with both fluids mixed (forward only).
- The log mean temperature difference (LMTD) and the LMTD of counterflow and parallel-flow exchangers from
  their four end temperatures; the correction factor `F` of shell-and-tube exchangers with `N` shells from
  the P-R relations, and the largest `P` that has an `F`.
- Rating: the duty and the two outlet temperatures from the inlet temperatures, the capacity rates and
  `UA`, for every arrangement; and one `effectiveness(arrangement, ntu, cr)` for all arrangements.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; no dependency on another ricemath crate (a private git dependency cannot be fetched by the
offline gate); dependency `libm` only, no dev-dependency.

Adjustments to the recommended scope and to the plan row (2026-11-30):

1. The plan row BUILD-2 names plate heat exchangers. Plate correlations (Nusselt and friction of chevron
   plates) are not in 0.1: they are a later release. A plate exchanger in counterflow or parallel flow uses
   the 0.1 effectiveness functions already.
2. The both-mixed crossflow effectiveness is not monotonic in NTU (for `Cr > 0` it has a maximum, near NTU = 3 to 5
   for `Cr` from 0.25 to 1; checked in the seed session with mpmath). An NTU from an effectiveness is ambiguous there, so
   the inverse is in two functions (spec/both_mixed_inverse.yaml): `crossflow_both_mixed_peak` gives the peak, and
   `crossflow_both_mixed_ntu` gives the lower NTU on the rising branch, below the peak. The inverse dispatcher over
   the arrangements, `rating::ntu`, rejects both fluids mixed.
3. The P-R-NTU relations are in 0.1 through the correction factor (`P`, `R` with `R` above 1 allowed) and
   the largest `P`. A separate `P` from NTU and `R` above 1 is not a function of its own: for `R <= 1`,
   `P` is the effectiveness; for `R > 1`, `P = eps / R` at `NTU_this = NTU R` (written in the docs of the
   rating row).
4. The crossflow both-unmixed function accepts NTU up to `1e6` (an `InvalidInput` above): the series needs
   about `24 sqrt(NTU)` terms beside the windows, and the integer index stays exact in `f32`.
5. No independent heat-exchanger package is a validation route: the Python package `ht` is not installed
   where the fixtures were made, and Shah and Sekulic was not read. Route S of the generator (an independent
   mpmath calculation: quadrature of the ODE solutions, the matrix exponential of the 1-2 shell ODEs, the
   gamma-function form and the double integral of the crossflow series) takes that place.

Later, not in 0.1: shell-side rating (Bell-Delaware and similar), plate heat exchanger correlations,
fouling resistance tables (databases), the `F` factor of other TEMA shells (E with odd
tube passes, G, H, J with two tube passes; F, J with one tube pass and X are in the Unreleased notes; the both-mixed crossflow `F` is done), unit types, the Python package (its own repository), calculator pages,
other languages, a comparison with an independent package or printed tables, the platform matrix of
the owner decision of 2026-11-28 (a row of its own after 0.1).

## Design points

| # | Point |
|---|---|
| C1 | A sealed trait `Float`, implemented for `f32` and `f64` only, with the constants (`ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`) and operations the functions need (`abs`, `min`, `max`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, conversions `from_f64`, `to_f64`). All of them except `abs`, `min`, `max` go through `libm`. |
| C2 | Units: the crate is unit-neutral. Give all temperatures in one unit; capacity rates (`m cp`), `UA` and duty in one consistent set (for example W/K, W/K, W). NTU = `UA / Cmin`, `Cr = Cmin / Cmax`, effectiveness `eps = Q / (Cmin (Th,in - Tc,in))`, `P`, `R` and `F` have no unit. |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Input rules, checked first, in the order of the arguments: `ntu` finite and at least 0 (crossflow both unmixed: at most `1e6`); `cr` finite in `[0, 1]`; `effectiveness` finite in `[0, 1]`; `shell_passes` at least 1; `dt_a`, `dt_b` finite and greater than 0; temperatures finite; `t_cold_in` at most `t_hot_in` in `rate`; `p` finite in `[0, 1]`; `r` finite and at least 0; `c_hot`, `c_cold` finite and greater than 0; `ua` finite and at least 0. `NoValue`: the inputs are valid but no value exists (an effectiveness at or above the largest value of the arrangement, an end difference that is not positive, a `P` at or above the largest `P`, a result above the largest value of the type). `NoConvergence`: the step limit of the solver. Helpers: `crate::error::{check_ntu, check_capacity_ratio, check_effectiveness, check_shell_passes, check_finite, check_non_negative, check_positive, value, above_largest}`. |
| C4 | The functions are free functions. Every function name is unique in the crate (it starts with its arrangement: `counterflow_`, `parallel_flow_`, `phase_change_`, `shell_tube_`, `crossflow_`), so the crate root can re-export all of them; `effectiveness`, `rate` and `log_mean_temperature_difference` are the general ones. |
| C5 | `Arrangement` (`#[non_exhaustive]`: `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed`, `CrossflowBothMixed`) and `Rating<T> { duty, t_hot_out, t_cold_out }` (`src/arrangement.rs`). For one fluid mixed, the caller names the mixed stream by its capacity rate (`Cmax` or `Cmin`); at equal capacity rates both give the same value. |
| C6 | The private solver `crate::solve::solve_monotone(f, lo, hi, grow, target)` (rule in its module doc): a bracket that can grow up (`hi` doubles) or down (`lo` halves), then at most 200 Illinois or bisection steps, stop at `hi - lo <= 2 EPSILON max(|lo|, |hi|)`. No allocation, no other crate. Only `crossflow_unmixed_ntu` uses it in 0.1; every other inverse has a closed form. |
| C7 | Stable forms. Each stub doc states the method to write, step by step. Where the textbook form cancels, the method does not: `exp_m1` and `ln_1p` for `1 - exp(-x)` and `ln(1 + x)`; the counterflow form `-e / (d - Cr e)` (no 0/0 at `Cr` near 1); the N-shell combination with `rho = 1 + w d` and `1 / (1 + d / g)`; the both-mixed crossflow with `h(t) = 1 / (1 - exp(-t)) - 1 / t` and its Bernoulli series for `t < 1/8`; the log mean with `ln_1p` when the ratio is at most 2; the `F` factor with `ln_1p` forms at `R` near 1. The one-shell formula `2 / (1 + Cr + S coth(NTU1 S / 2))` is the 1-2 exchanger; it is used for 4, 6, ... tube passes too (the usual model). |
| C8 | Crossflow, both fluids unmixed: `eps = (1 / y) sum_n P(n + 1, x) P(n + 1, y)` with `x = NTU`, `y = Cr NTU` and `P` the Poisson upper tail. The method takes the Poisson weights relative to the weight at the mode (no underflow at a large NTU), sums each tail from its small end (exact at a small NTU), and ends each window where the weight is at most `EPSILON^2`; the terms below both windows are 1 each. The exact steps are in the stub doc of `src/crossflow_unmixed.rs`. |
| C9 | Accuracy. Each fixture row holds its bound: `|y - o| <= k eps scale` (`eps = 2^-52` or `2^-23`). `scale` is `|o|` for the effectiveness functions, the log mean, the largest `P`; `|o| + sum of |a do/da|` over the arguments for the two exchanger LMTD functions, `F` and `rate` (a relative rounding of an input); for an inverse function `|o| + min(|v / v'|, sqrt(2 |v| / (eps |v''|)))` (the condition of a root). `k` of a forward function is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16, per function and variant: in the seed every forward function has `k = 16` except `crossflow_unmixed_effectiveness` (128 in f64, 64 in f32: the mirror reaches 16.5 and 10.0 units) and some variants of `effectiveness` and `rate` that call it (32 and 64). `k = 256` for every inverse row (not measured: no float mirror of the inverse methods). The textbook forms fail the bounds in the hard cases (`tests/replay_guard.rs` holds one such test for the seed: the textbook counterflow form). |
| C10 | Fixtures: one file pair `tests/fixtures/values.tsv` and `values_f32.tsv` for all 22 functions, columns `function variant a1 a2 a3 a4 a5 error o o_dec scale k x mono`. Grids: NTU 0, 1e-8, 1e-4, 0.01, 0.1, 0.5, 1, 2, 3, 5, 10, 20, 50, 100, 1e3, 1e4; `Cr` 0, 1e-6, 0.25, 0.5, 0.75, 0.9, `1 - 2^-12`, `1 - 2^-20`, 1; shells 1, 2, 4; inverse rows at the forward values of NTU up to 50 (crossflow unmixed: 7 NTU values and 6 `Cr` values), plus 0, 1 and values above the largest effectiveness; an inverse row within `1024 eps` of the largest effectiveness is not written (the root is too ill-conditioned for a bound: 25 rows in f64, 73 in f32); LMTD end ratios 1 to 1e4 and `1 + 2^-30`, `1 + 1e-6`; `F` at `R` 0 to 4 with `1 +- 2^-20` and `P` from 0 to `1 - 2^-16` times the largest `P` and 1.001 times it; rating: 9 cases times 8 arrangements times 3 fields; input error rows for every argument. |
| C11 | One public module per row (`flow_inverse`, `shell_tube`, `crossflow_unmixed`, `crossflow_mixed`, `crossflow_inverse`, `lmtd`, `correction`, `rating`), declared in the seed. A stub holds only its doc (row, signatures, spec name, method). Only the seed functions are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. No dev-dependency; `tests/common/mod.rs` switches off `dead_code` for itself only. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded: the formulas are written from
the effectiveness-NTU and LMTD relations of two-stream exchangers. Each spec cites Shah and Sekulic (the
source that the plan names) with `read: none` and no locator. No code of another heat-exchanger library
was read or copied (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The closed form of each relation in mpmath at 70 digits; the crossflow both-unmixed series with the Poisson tails summed from the far end to convergence; for an inverse function the root of the route O forward function by a bracketing solver in mpmath | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: `mpmath.quad` of the temperature difference along the exchanger with the energy balance (counterflow, parallel flow, `Cr = 0`); the matrix exponential of the three ODEs of the 1-2 shell (shell stream and two tube passes) as a boundary value problem, and the `N` shells as a linear system of their outlet temperatures; the crossflow series with `mpmath.gammainc` (NTU up to 100) and its double integral of the kernel `exp(-a - b) I0(2 sqrt(a b))` at 3 points (40 digits); `mpmath.quad` of the ODE of the mixed stream (one fluid mixed); the textbook form at 120 digits (both mixed: no independent derivation); `mpmath.quad` of `a^(1 - t) b^t` (LMTD); the ratio of the counterflow NTU to the shell NTU found by root finding (`F`); the closed forms of the inverse functions or Newton steps from another start, and the residual. The generator stops when O and S differ by more than 1e-45 relative (largest difference: 1.5e-57 in f64) | the generator only |
| X | numpy float64 of the textbook form (forward and closed inverses), `scipy.special.gammainc` for the crossflow series, `scipy.optimize.brentq` for its inverse: a coarse check (an `x` farther than 1e-6 scale from `o` is dropped) | the `x` column |
| P | Properties: `eps` in `[0, 1]`, rising with NTU (the `mono` column), `Cr = 0` gives `1 - exp(-NTU)` for every arrangement, parallel flow at most counterflow, the limits at a small and a large NTU, continuity at `Cr = 1` and `R = 1`, round trips of the inverse functions, the energy balance of a rating, `F` of the other stream | `tests/common/`, the test files |

There is no independent heat-exchanger package route in this seed.

Hard cases in the fixtures: `Cr = 1 - 2^-20` and `1 - 2^-12` (the 0/0 forms of counterflow and of the
N-shell combination); NTU 1e-8 (cancellation of `1 - exp(-x)`) and NTU 1e4 (the crossflow series with
about 2400 terms in the window); `R = 1 +- 2^-20` for `F`; `P` at `1 - 2^-16` times the largest `P` (F near
0); near-equal end differences of the LMTD; the f32 file with its own rounded inputs.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
functions are set from a float mirror of the stated method (forward functions) or from the condition of the
problem (inverse functions), not from the code of the row. If a row cannot meet a tolerance with a correct
method, the author does not change the fixture and writes in the commit message: the function, the fixture
rows (variant, arguments), the largest measured error in units of the fixture bound, and the method used.
The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, solver, `flow`, oracle, fixtures, stubs, specs, gate | - |
| FLOW-NTU-INVERSE | `flow_inverse`: 3 functions | - |
| SHELL-AND-TUBE-EFFECTIVENESS | `shell_tube`: 2 functions | - |
| CROSSFLOW-UNMIXED-SERIES | `crossflow_unmixed`: 1 function | - |
| CROSSFLOW-MIXED | `crossflow_mixed`: 5 functions | - |
| LMTD | `lmtd`: 3 functions | - |
| CORRECTION-FACTOR | `correction`: 2 functions | - |
| CROSSFLOW-UNMIXED-INVERSE | `crossflow_inverse`: 1 function | crossflow series row |
| RATING | `rating`: `effectiveness` and `rate` | shell-and-tube, crossflow series, crossflow mixed rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 22 functions in f64 and f32, error details, generated header, C test, no_std static library, fixture replay through C, input checks, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | Private WebAssembly module, JavaScript wrapper and declarations, native fixture replay, gate and documented Node example in docs/wasm.md | C library rows |
| PYTHON-1 to -4 | Private ctypes package, every function in f64 and f32, fixture and thread replay, gate and checked example in docs/python.md (not published, no wheel) | C library rows |

Each function row edits only its own module file and spec file and creates its own test file, so the six
rows without a dependency run in parallel without conflicts.

## Not measured or not done in the seed

- The tolerance factor of the inverse functions (`k = 256`) is not measured by a float mirror. The scale of
  each inverse row holds the condition of the root.
- The tolerances of the stub functions are not yet met by crate code (no code exists); the seed tests prove
  that the oracle values meet them and that broken values fail (`tests/replay_guard.rs`). The float mirror
  uses the C library of the host for `exp`, `expm1`, `log1p` and `sqrt`, the crate uses `libm`; the factor 4
  covers the difference.
- No comparison with Shah and Sekulic tables or with another heat-exchanger package (not read, not
  installed, nothing downloaded).
- Route S of the 1-2 shell is skipped above NTU 20 for one shell (the matrix exponential loses digits) and
  route S of the crossflow series above NTU 100 (time); route O alone covers those rows.
- The no_std build for `thumbv7em-none-eabihf` is a SKIPPED line in the gate when the target is not
  installed. `cargo test --no-default-features` runs the no_std mode on the host.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
