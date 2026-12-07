SVERIF definitions of done, written from the inputs only, 2026-12-06, base 63c4556

## Input limits

- Read: PLAN.md (scope, design points C1 to C11, sources, fixture rule), PROVENANCE.md, the 16 files of spec/ (field lines only), the `pub use` and `pub mod` lines of src/lib.rs, `pub fn` lines of src/*.rs, the names in capi/include/ricemath_hx.h, and the function and error names of wasm/, go/, go/cgo/ and python/ricemath_ht_hx/ (line filters only).
- Not read: function bodies, tests/, capi/tests/, go/*_test.go, python/*/tests/, tools/oracle/. No test was run.
- SKIPPED: the upstream Python package `ht` (MIT) and Shah and Sekulic are not on this machine (PROVENANCE.md says so). No download was tried. The public function list of the upstream module is therefore not available; D1.8 asks SVERIF-2 to compare it when a copy exists. Route X (numpy, scipy) is used where installed; if it is not, SVERIF-2 writes SKIPPED and uses route O only.
- No reference value is typed here. SVERIF-2 draws every new point with the crate oracle (route O at 70 digits, route S for cross checks) or route X.
- Notation: "new point" means a point not in tests/fixtures/. "tol" is the bound of the spec or of PLAN.md C9 for that function. eps = 2^-52 (f64) or 2^-23 (f32).
- Finding already visible from the inputs (doc level): PLAN.md scope item 2 says there is no inverse for both-mixed crossflow, but spec/both_mixed_inverse.yaml and the C header have `crossflow_both_mixed_ntu` and `crossflow_both_mixed_peak`. PLAN.md also says other languages are later, but bindings exist (owner plans 13 and 41).

## D1 Scope complete

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D1.1 | The 22 functions of the PLAN.md scope exist as `pub fn` and are re-exported at the crate root: counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness, counterflow_ntu, parallel_flow_ntu, phase_change_ntu, shell_tube_effectiveness, shell_tube_ntu, crossflow_unmixed_effectiveness, crossflow_unmixed_ntu, crossflow_cmax_mixed_effectiveness, crossflow_cmin_mixed_effectiveness, crossflow_both_mixed_effectiveness, crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_ntu, log_mean_temperature_difference, counterflow_lmtd, parallel_flow_lmtd, shell_tube_correction_factor, shell_tube_max_p, effectiveness, rate | PLAN.md Scope; C10 (22 functions) | `grep -n 'pub use' src/lib.rs` and compare the names |
| D1.2 | The types `Arrangement` (7 variants, `non_exhaustive`), `Rating<T>` (duty, t_hot_out, t_cold_out), `Error` (InvalidInput, NoValue, NoConvergence, `non_exhaustive`) and the sealed trait `Float` exist and are exported | PLAN.md C1, C3, C5 | grep `pub use` and `pub enum`; list the variants |
| D1.3 | `Float` is implemented for `f32` and `f64` only, has the constants ZERO, ONE, TWO, HALF, PI, NAN, EPSILON, MAX, MIN_POSITIVE, MANTISSA_DIGITS, and cannot be implemented outside the crate | PLAN.md C1 | read the trait lines; compile a one-line external impl and expect an error |
| D1.4 | Every function of D1.1 compiles for f32 and for f64 (generic over `Float`), with the spec signature | spec/*.yaml `signatures` | grep `signatures` of each spec against `pub fn` lines |
| D1.5 | Functions in the spec files but not in the PLAN.md scope list exist and are named in D1.5 to D1.7: series_counterflow_effectiveness, series_counterflow_unit_effectiveness, series_parallel_effectiveness, series_parallel_unit_effectiveness (spec series_units) | spec/series_units.yaml | grep `pub fn` in src/shell_tube.rs |
| D1.6 | counterflow_temperatures_at, parallel_flow_temperatures_at (spec flow_profiles), p_and_r, mean_temperature_difference, ua_from_temperatures (spec mean_difference), correction_factor (spec correction_any), ntu, size_ua (spec sizing) exist | spec/flow_profiles, mean_difference, correction_any, sizing | grep `pub fn` in src/flow.rs, lmtd.rs, correction.rs, rating.rs |
| D1.7 | crossflow_unmixed_effectiveness_approx (spec crossflow_approximation), crossflow_both_mixed_peak, crossflow_both_mixed_ntu (spec both_mixed_inverse) exist | spec/crossflow_approximation, both_mixed_inverse | grep `pub fn` in src/crossflow_unmixed.rs, crossflow_mixed.rs |
| D1.8 | Each public function of the upstream `ht` heat exchanger module is either in D1.1 to D1.7 or in the PLAN.md "Later, not in 0.1" list (shell-side rating, plate correlations, fouling tables, F of crossflow and TEMA shells E-odd, F, G, H, J, X, unit types); a function in neither is named as a finding. Upstream list not available here (see input limits) | PLAN.md Later list; PROVENANCE.md | read the upstream module index at the pinned version if present, else write SKIPPED |
| D1.9 | Plate heat exchanger correlations are absent (PLAN.md adjustment 1) and a plate exchanger in counterflow or parallel flow uses D1.1 functions; the docs say so | PLAN.md adjustment 1 | grep the README and docs for "plate" |
| D1.10 | No `todo!`, `unimplemented!`, stub error or stub-only module remains in src/, capi/src, wasm/src | AGENTS.md 3.4; PLAN.md C11 | `grep -rn 'todo!\|unimplemented!' src capi/src wasm/src` returns nothing; read each module doc for "stub" |
| D1.11 | All 16 spec files have `status: implemented`, and every name in each `functions` field exists | spec/*.yaml | `grep -h '^status:' spec/*.yaml \| sort \| uniq -c` shows 16 implemented; `tools/check_specs.py` passes |
| D1.12 | Dependencies are `libm` only, no dev-dependency, no other ricemath crate; `publish = false` | PLAN.md owner rules; AGENTS.md 1.4 | read Cargo.toml dependency tables |
| D1.13 | `#![forbid(unsafe_code)]` is in src/lib.rs; the crate builds with `no_std` and the default feature `std`; no allocation in src/ | PLAN.md owner rules; AGENTS.md 3.4 | grep; `cargo build --no-default-features` |
| D1.14 | The crate root has the version item (doc line "The crate version, from Cargo.toml") and it equals the Cargo.toml version | src/lib.rs | grep `pub const\|pub fn` for the version item |

## D2 Formula correct (new points, route O, route X where available)

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D2.1 | counterflow, parallel flow and Cr = 0 effectiveness (3 functions) agree with the spec formula at 20 new points each (NTU log-uniform in 1e-9 to 1e4, Cr in [0,1] including Cr within 1e-9 of 1), within tol | spec/flow.yaml formula | fresh oracle points, compare relative error / tol |
| D2.2 | counterflow, parallel flow and Cr = 0 NTU (3 functions) agree with route O root at 20 new points each | spec/flow_inverse.yaml | fresh oracle points |
| D2.3 | shell_tube_effectiveness and shell_tube_ntu agree with route O (and route S, the 1-2 shell matrix exponential) for N = 1, 2, 3, 5, 8 (N = 3, 5, 8 are not in the fixtures) | spec/shell_tube.yaml; C10 | fresh oracle points including N not in {1, 2, 4} |
| D2.4 | crossflow_unmixed_effectiveness agrees with the Poisson series (route O) and `scipy.special.gammainc` (route X) at 20 new points, NTU up to 1e6 | spec/crossflow_unmixed.yaml; C8 | fresh oracle points; route X to 1e-6 relative |
| D2.5 | crossflow_unmixed_ntu agrees with route O and with `scipy.optimize.brentq` (route X) at 10 new points | spec/crossflow_inverse.yaml | fresh points |
| D2.6 | Cmax-mixed and Cmin-mixed effectiveness and NTU (4 functions) agree with route O at 20 new points each | spec/crossflow_mixed.yaml | fresh points |
| D2.7 | both-mixed effectiveness agrees with the textbook form at 120 digits at 20 new points, including NTU < 1/8 (Bernoulli series branch) | spec/crossflow_mixed.yaml; C7 | fresh points |
| D2.8 | crossflow_both_mixed_peak and crossflow_both_mixed_ntu agree with route O (peak by maximizing the forward function in mpmath; the inverse by root finding on [0, N_peak]) at 10 new Cr values | spec/both_mixed_inverse.yaml | fresh points |
| D2.9 | log_mean_temperature_difference, counterflow_lmtd, parallel_flow_lmtd agree with `(a-b)/ln(a/b)` at 120 digits at 20 new points each, including the ratio at most 2 branch and a/b within 1e-9 of 1 | spec/lmtd.yaml; C7 | fresh points |
| D2.10 | counterflow_lmtd takes a = Th,in - Tc,out and b = Th,out - Tc,in; parallel_flow_lmtd takes a = Th,in - Tc,in and b = Th,out - Tc,out | spec/lmtd.yaml formula | one hand-made case per function, value from the oracle |
| D2.11 | shell_tube_correction_factor agrees with route O at 20 new (P, R, N) points, including R within 1e-9 of 1 and R > 1 | spec/correction.yaml | fresh points |
| D2.12 | shell_tube_max_p agrees with route O at 10 new R values and N in {1, 2, 3} | spec/correction.yaml | fresh points |
| D2.13 | correction_factor (any arrangement) agrees with NTU_counterflow / NTU_arrangement (R <= 1) and the R > 1 swap v = P R, cr = 1/R at 10 new points per arrangement; for ShellTube it equals shell_tube_correction_factor | spec/correction_any.yaml | fresh points; equality check |
| D2.14 | p_and_r, mean_temperature_difference, ua_from_temperatures agree with the spec formulas at 10 new points each | spec/mean_difference.yaml | fresh points |
| D2.15 | effectiveness(arrangement, ntu, cr) equals the dedicated function for each of the 7 arrangements at 10 new points each (bit equal) | spec/rating.yaml | compare outputs |
| D2.16 | rate gives Cmin, Cr, NTU = UA/Cmin, Q = eps Cmin (Th,in - Tc,in), Th,out and Tc,out as in the spec, for 7 arrangements at 5 new points each | spec/rating.yaml | fresh points |
| D2.17 | ntu and size_ua agree with `UA = ntu(duty/(Cmin dT), Cmin/Cmax) Cmin` at 5 new points per arrangement | spec/sizing.yaml | fresh points |
| D2.18 | series_*_effectiveness agree with `(q^N-1)/(q^N-Cr)` and `(1-(1-e1(1+Cr))^N)/(1+Cr)` and the unit forms take the Nth root, at 10 new points | spec/series_units.yaml | fresh points |
| D2.19 | The temperature profile functions agree with the integral of the ODE (`mpmath.quad`, route S) at z = 0.1, 0.5, 0.9 at 5 new cases | spec/flow_profiles.yaml | fresh points |
| D2.20 | crossflow_unmixed_effectiveness_approx stays within absolute 0.04 of the exact series on NTU <= 50, Cr in [0,1] (grid of 200 new points), and equals the formula of the spec | spec/crossflow_approximation.yaml range_note | fresh grid |
| D2.21 | Where route X is available, the forward functions agree with numpy float64 textbook forms within 1e-6 of scale at the new points (coarse check) | PLAN.md route X | route X run, else SKIPPED |
| D2.22 | f32 results equal the f64 result of the same rounded inputs, rounded once, within the f32 tol (k eps scale, k per C9) | PLAN.md C9; D45 | compare f32 and f64 at 100 new points |

## D3 Edges

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D3.1 | Each of the 22 scope functions returns InvalidInput naming the argument for NaN, +inf and -inf in each float input (f32 and f64) | PLAN.md C3 | table-driven call per argument; check the `name` |
| D3.2 | ntu < 0 gives InvalidInput ntu; ntu = 0 gives effectiveness 0 for every arrangement; effectiveness 0 gives NTU 0 | PLAN.md C3; flow.yaml | calls |
| D3.3 | cr outside [0,1] (-1e-300, 1 + 2^-52, 2) gives InvalidInput cr; cr = 0 and cr = 1 are accepted | PLAN.md C3 | calls |
| D3.4 | Arguments are checked in argument order: with two bad inputs the first named argument is reported | PLAN.md C3 | calls with two bad arguments |
| D3.5 | counterflow with Cr = 1 is its own branch: effectiveness NTU/(1+NTU) exactly in form, no NaN; Cr = 1 - 2^-20 and 1 - 2^-40 are within tol of the oracle | PLAN.md scope, C7 | fresh points |
| D3.6 | Continuity at Cr = 1 of counterflow, N-shell and series functions (difference of Cr = 1 and Cr = 1 - 2^-30 results below 1e-6) | PLAN.md C7 | calls |
| D3.7 | Effectiveness inverses return NoValue at or above the largest effectiveness: 1 (counterflow, N shells counterflow-series), 1/(1+Cr) (parallel flow), (1-exp(-Cr))/Cr (Cmax mixed), 1 - exp(-1/Cr) for Cr > 0 and 1 at Cr = 0 (Cmin mixed; NoValue above the rounded limit, finding F7), the value at NTU = 1e6 (crossflow unmixed), the peak (both mixed) | spec range_note fields | calls at the limit and above |
| D3.8 | Effectiveness = 1 (counterflow, Cr < 1): NoValue, not infinity; effectiveness = 0 returns 0; effectiveness outside [0,1] gives InvalidInput effectiveness | PLAN.md C3; flow_inverse.yaml | calls |
| D3.9 | crossflow_unmixed_effectiveness accepts ntu = 1e6 and gives InvalidInput ntu for the next float above it; NTU = 1e6 does not take longer than 1 s | PLAN.md adjustment 4 | calls, timing |
| D3.10 | shell_passes = 0 gives InvalidInput shell_passes; shell_passes = 1 equals the 1-2 exchanger; very large shell_passes (u32::MAX) gives a finite value or NoValue, never a panic or a hang | spec/shell_tube.yaml | calls |
| D3.11 | The 1-2 shell branch switches (NTU1 S/2 large: coth to 1; small: series) have no jump: values at the switch point and its two neighbors in float order are within tol of the oracle | PLAN.md C7 | oracle points at the switch (found by reading the module doc line only) |
| D3.12 | The log-mean branch at a/b = 2 (ln_1p form to ln form) has no jump above tol; a = b gives a; dt_a or dt_b of 0 or negative gives InvalidInput | spec/lmtd.yaml | points at a/b = 2 +- 1 ulp |
| D3.13 | Exchanger LMTD functions give NoValue for an end difference not > 0 (temperature cross) and InvalidInput for a non-finite temperature, naming it | spec/lmtd.yaml range_note | calls |
| D3.14 | Both-mixed effectiveness at NTU < 1/8 (Bernoulli series) and NTU = 1/8 has no jump above tol | PLAN.md C7 | points around 1/8 |
| D3.15 | shell_tube_correction_factor: P = 0 gives F = 1; P at or above the largest P gives NoValue; P R >= 1 gives NoValue; R = 0 gives F = 1; R = 1 branch is continuous with R = 1 +- 2^-20 | spec/correction.yaml | calls |
| D3.16 | correction_factor with CrossflowBothMixed gives InvalidInput arrangement; ntu with it gives InvalidInput arrangement | spec/correction_any.yaml; sizing.yaml | calls |
| D3.17 | rate: t_cold_in > t_hot_in gives InvalidInput t_cold_in; equal inlets give duty 0 and both outlets equal to the inlet; ua = 0 gives duty 0; c_hot or c_cold <= 0 gives InvalidInput | PLAN.md C3; rating.yaml | calls |
| D3.18 | rate with ua = +max finite gives a finite result or NoValue, never NaN | spec/rating.yaml | call |
| D3.19 | size_ua with equal inlets: duty 0 gives 0, duty > 0 gives NoValue | spec/sizing.yaml | calls |
| D3.20 | Subnormal inputs (smallest subnormal and 2.2250738585072014e-308 for f64, 1.4e-45 for f32) give a finite result in range or a defined error for ntu, effectiveness, cr, dt_a, dt_b, p, r, ua, c_hot, c_cold | task text D3 | calls with `f64::from_bits(1)` and f32 |
| D3.21 | The largest finite value (`MAX`) as ntu gives effectiveness 1 (or the limit) without NaN, except crossflow unmixed (InvalidInput above 1e6); as dt_a, dt_b, c_hot, c_cold, ua it gives a finite value or NoValue, never NaN or panic | task text D3 | calls |
| D3.22 | f32 overflow: an f64 result that exceeds `f32::MAX` returns NoValue in f32 (for example `ua_from_temperatures`, `size_ua`, `rate` outlets), where f64 returns a value | PLAN.md C3 "above the largest value of the type" | calls with large f64 inputs cast to f32 |
| D3.23 | f32 loss: f32 NTU 1e-8 and Cr = 1 - 2^-20 (rounds to 1 - 2^-20 in f32) stay within f32 tol, with no 0/0 | PLAN.md C10 | f32 fixture-like new points |
| D3.24 | Each Error variant is reachable from a public call: InvalidInput (any bad input), NoValue (effectiveness at the limit), NoConvergence (a call that exhausts the 200 solver steps, or SVERIF-2 writes "unreachable from public input" with the reason) | PLAN.md C3, C6 | calls; if NoConvergence cannot be reached, report as a finding |
| D3.25 | `Display` of each Error variant prints the name and reason; `core::error::Error` is implemented; the enum is `non_exhaustive` | PLAN.md C3 | doc test or format call |
| D3.26 | crossflow_both_mixed_peak: Cr = 0 gives NoValue; both_mixed_ntu: v = 0 gives 0, v >= peak gives NoValue | spec/both_mixed_inverse.yaml | calls |
| D3.27 | Cr near 0 (1e-300, subnormal) in crossflow unmixed, Cmax mixed, Cmin mixed: finite results equal to the Cr = 0 form within tol | PLAN.md C10 (Cr 1e-6) | calls |
| D3.28 | counterflow_temperatures_at and parallel_flow_temperatures_at: z = 0 gives the hot inlet, z = 1 gives the hot outlet of rate; z outside [0,1] or NaN gives InvalidInput z | spec/flow_profiles.yaml | calls |

## D4 Properties

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D4.1 | Every effectiveness function is in [0,1] for all valid inputs (random 10000 points per function, f64 and f32) | PLAN.md route P | property run |
| D4.2 | Every effectiveness function rises with NTU, except crossflow both mixed, which rises up to the peak then falls | PLAN.md route P; adjustment 2 | grid of 200 NTU per Cr, check the sign of differences |
| D4.3 | Effectiveness falls (does not rise) with Cr at fixed NTU for counterflow, parallel flow, shell-tube, crossflow unmixed, Cmax and Cmin mixed | field knowledge (Cmin / Cmax) | grid |
| D4.4 | Cr = 0 gives `1 - exp(-NTU)` for all 7 arrangements | PLAN.md route P | 20 NTU values, bit-near equal |
| D4.5 | Parallel flow <= counterflow for all NTU, Cr | PLAN.md route P | grid |
| D4.6 | Ordering at the same NTU, Cr: counterflow >= shell-tube N=1 >= parallel flow and counterflow >= crossflow unmixed >= parallel flow (counterflow against crossflow unmixed up to NTU 50, finding F8); shell-tube N=1 and crossflow unmixed have no fixed order (finding F10) | field knowledge; the closed forms of spec/flow.yaml, spec/shell_tube.yaml and spec/crossflow_unmixed.yaml | grid |
| D4.7 | Limit NTU to infinity: counterflow eps to 1 (Cr <= 1); parallel flow: eps to 1/(1+Cr); Cmax mixed: (1-exp(-Cr))/Cr; Cmin mixed: 1 - exp(-1/Cr) for Cr > 0 and 1 at Cr = 0 (finding F7) | spec range_note fields; the Cmin-mixed limit from the closed form in the module doc of src/crossflow_mixed.rs and the `crossflow_cmin_mixed_ntu` doc (spec/crossflow_mixed.yaml range_note still says 1) | NTU = 1e4 and 1e6 points |
| D4.8 | Small NTU limit: eps / NTU tends to 1 for all arrangements as NTU goes to 0 | field knowledge | points at NTU 1e-8, 1e-12 |
| D4.9 | Round trip: NTU(eps(NTU, Cr), Cr) equals NTU within the condition bound of C9 for counterflow, parallel flow, Cr = 0, shell-tube N = 1, 2, 4, crossflow unmixed, Cmax mixed, Cmin mixed (below the limit), both mixed on [0, peak] | PLAN.md route P | 100 points per function |
| D4.10 | Round trip F: counterflow NTU(P, R) / shell_tube_NTU with F gives back NTU; and the P of `shell_tube_max_p` makes F go to 0 | spec/correction.yaml | points |
| D4.11 | F in (0, 1] for valid inputs; F = 1 at R = 0; F falls with P at fixed R | field knowledge | grid |
| D4.12 | Symmetry: F computed for the hot stream (P, R) equals F computed for the cold stream (P R, 1/R) (F of the other stream) | PLAN.md route P | 50 points |
| D4.13 | N shells: effectiveness rises with N at fixed total NTU and tends to counterflow as N grows; N = 1 equals the 1-2 formula | field knowledge; shell_tube.yaml | N = 1..64 |
| D4.14 | series_units with N = 1 returns the input; series counterflow of N units equals counterflow effectiveness at NTU N * NTU1 | spec/series_units.yaml | points |
| D4.15 | Equal capacity rates: Cmax-mixed and Cmin-mixed effectiveness are equal when Cr = 1 | PLAN.md C5 | 20 NTU values |
| D4.16 | Energy balance of rate: c_hot (Th,in - Th,out) = c_cold (Tc,out - Tc,in) = duty within 4 eps relative, for 7 arrangements, f32 and f64 | PLAN.md route P | 1000 random cases |
| D4.17 | Second law within the rounding of the temperatures: Th,out >= Tc,in - t and Tc,out <= Th,in + t for counterflow, and Tc,out <= Th,out + t for parallel flow in rate, with t = 4 eps max(abs(Th,in), abs(Tc,in)) (near equilibrium the rounded outlets can cross, finding F9) | field knowledge; f64 rounding of the outlet temperatures | random cases |
| D4.18 | rate with ua to infinity (1e6 Cmin) gives eps to the limit of D4.7; ua = 0 gives no heat | PLAN.md route P | calls |
| D4.19 | LMTD is symmetric in (a, b), lies between min and max of (a, b), is below the arithmetic mean, and scales linearly: LMTD(k a, k b) = k LMTD(a, b) | field knowledge | 1000 random points |
| D4.20 | LMTD identity: Q = UA LMTD for counterflow and parallel flow where Q comes from rate (relative error at most 1e-12 + 8 eps max(abs(Th,in), abs(Tc,in)) / min(end differences) in f64 for NTU up to 20; the second term is the condition of the LMTD of rounded outlets, finding F9) | field knowledge; condition of the LMTD | random cases |
| D4.21 | Mean difference identity: ua_from_temperatures(duty, ...) equals size_ua for the same arrangement and the same temperatures | spec/mean_difference.yaml; sizing.yaml | 20 cases |
| D4.22 | p_and_r of the hot and the cold stream are linked: P_cold R_cold = P_hot, R_hot = 1/R_cold | spec/mean_difference.yaml | 20 cases |
| D4.23 | Counterflow temperature profile is monotonic from hot inlet to hot outlet and stays above the cold-stream profile at the same z (no cross) | spec/flow_profiles.yaml | grid in z |
| D4.24 | Crossflow unmixed lies between counterflow and parallel flow; the approximation function is in [0,1] and rises with NTU | PLAN.md route P; approximation spec | grid |
| D4.25 | Scale invariance: results depend on NTU and Cr only, so scaling c_hot, c_cold and ua by one factor leaves `rate` temperatures unchanged (within 4 eps) | PLAN.md C2 | 100 cases |
| D4.26 | Argument swap: rate with (c_hot, c_cold) swapped and the hot and cold inlets exchanged gives the mirrored outlets for symmetric arrangements | PLAN.md C2 | 20 cases |
| D4.27 | f32 and f64 agree: for the same exactly representable inputs the f32 result is within 4 f32 eps of the f64 result for each function (not for ill-conditioned inverses; those within the C9 condition bound) | PLAN.md D45 | 100 points per function |

## D5 Bindings agree

Surfaces present on the base: C library (capi/, header capi/include/ricemath_hx.h, functions `rm_hx_*`, 76 names with an `_f32` twin), wasm (wasm/src/lib.rs, `rm_hx_wasm_*`, 11 exports, dispatch by function index), Go pure (go/, 99 exported functions), Go cgo (go/cgo/, 47 exported functions), Python ctypes (python/ricemath_ht_hx/, `PUBLIC` list in `_functions.py`, exception classes in `_errors.py`). No pyo3 or SIMD source was found on the base; those are not findings.

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D5.1 | C: each public function of D1.1 to D1.7 has an `rm_hx_<name>` and an `rm_hx_<name>_f32` in the header; names that differ from the Rust name (`rm_hx_peak`, `rm_hx_ntu`, `rm_hx_rating`, `rm_hx_rate`) are listed and none is missing | capi header | list diff of header names against Rust `pub fn` |
| D5.2 | C: the status codes OK 0, INVALID_INPUT 1, NO_VALUE 2, NO_CONVERGENCE 3, NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6 map each Rust Error variant (and a null output pointer gives 4) | capi header defines | call each error path; `rm_hx_error_kind_name` text |
| D5.3 | C: the arrangement codes 0 to 6 map to the 7 `Arrangement` variants in order, and the shell passes argument is passed for ShellTube | capi header defines | one call per code against Rust |
| D5.4 | C: `rm_hx_error_detail` returns the argument name and the expected-bit (`RM_HX_DETAIL_EXPECTED`) for InvalidInput | capi header | call |
| D5.5 | C: a C program replays values.tsv and values_f32.tsv for the 22 scope functions within the route tolerances of each row (k eps scale) | fixtures; C9 | run the capi replay if present, or a short harness; count rows and failures |
| D5.6 | C: `rm_hx_version` equals the Cargo.toml version | capi header | call |
| D5.7 | wasm: the module exports the 11 functions `rm_hx_wasm_*` and its function table (`function_count`, `function_name`) lists every public function once; names match D5.1 | wasm/src/lib.rs | read the name table with a line filter; call `function_count` |
| D5.8 | wasm: `rm_hx_wasm_call` (f64) and `rm_hx_wasm_call_f32` (f32) run each function; the status code maps each error variant (`rm_hx_wasm_status_name`) | wasm/src/lib.rs | node script calling each index |
| D5.9 | wasm: replay of the fixtures within the route tolerances for f64 and f32 | fixtures; C9 | node replay |
| D5.10 | Go pure: the package exports one function per public function with an `F32` twin where the spec names both, plus the types Arrangement, Rating, the error type; none missing against D1 | go/*.go | `grep -n '^func [A-Z]' go/*.go` against D1 |
| D5.11 | Go pure: the errors map the 3 Rust variants to distinct Go error values or kinds that `errors.Is` or `errors.As` can tell apart | go/errors.go | `go vet` and a 3 case call |
| D5.12 | Go pure: replay of the fixtures within the route tolerances | go/replay_test.go (name only) | `go test` for the replay test only, if Go exists; else SKIPPED |
| D5.13 | Go cgo: `ErrorKind`, `ErrorKindName`, `Version`, and one function with an `F32` twin for each of the C functions; `Effectiveness` and `Rate` take an Arrangement; none missing against D5.1 | go/cgo/hthxcgo.go | list diff |
| D5.14 | Go cgo: results equal the C library results bit for bit on 100 new points per function, and equal Go pure within the route tolerance | go/cgo | compare |
| D5.15 | Python ctypes: every name in `PUBLIC` exists in `__init__.pyi`, calls the C function of D5.1, and the f32 variants are reachable | python/ricemath_ht_hx/ | `python -I` list of `PUBLIC` against the header |
| D5.16 | Python ctypes: the exception classes InvalidInputError, NoValueError, NoConvergenceError, NullPointerError, PanicError, UnknownError, LibraryNotFoundError derive from HtHxError and map status 1 to 6 | python/ricemath_ht_hx/_errors.py | one call per status |
| D5.17 | Python ctypes: replay of the fixtures within the route tolerances | fixtures; C9 | short script reading values.tsv |
| D5.18 | All five surfaces give the same status class (ok, invalid, no value) on the same 50 bad-input calls | D3 | cross call table |
| D5.19 | All five surfaces give results within the route tolerance of the Rust crate on the same 100 new points per function, f64 and f32 | D2 | cross call table |
| D5.20 | A function that an open binding row will add, and a binding absent from the base, is listed under "not present", not as a failure | task text D5 | note in the report |

## D6 Docs

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D6.1 | Each public `pub fn` has a doc comment with units (or "unit-neutral" per C2), valid range, citation and the f32 rule | task text D6; PLAN.md C2 | `RUSTDOCFLAGS='-D missing_docs' cargo doc`; read the doc of each function |
| D6.2 | Each public function states which of the two f32 rules it uses: "computes in f64 and rounds once" (published f64 coefficients, for example the crossflow approximation 0.22 and 0.78) or "uses the caller's number type" | owner decision D45 | grep the doc of each function for the rule |
| D6.3 | Each public function has one example that compiles and runs (doc test) | task text D6 | `cargo test --doc` (count examples per function) |
| D6.4 | The doc of each function names its citation with source, locator and `read` value (direct, via, none), and a locator is only given where `read` is direct or via | AGENTS.md section 4 | read spec `citations` and doc |
| D6.5 | The docs state each error condition with the variant, the argument name and the reason | PLAN.md C3 | read docs against D3 |
| D6.6 | README.md and docs/ bind guides (c-api, go, python, wasm) list the same functions as D1 and name the error mapping of D5 | docs/*.md names | grep names |
| D6.7 | An outdated PLAN.md sentence (for example "other languages later", "no inverse for both mixed") is a doc finding, not a code finding | task text D5 | list in the report |
| D6.8 | docs/validation-report.json is current: the function and row counts equal those of the fixtures | AGENTS.md 3.6 | read the json and count rows with `cut`/`wc` |
| D6.9 | No source text, code, comment or doc names a build machine, a development branch or an absolute path of a machine | AGENTS.md 1.5 | `grep -rn '/home/\|/data/' src docs README.md capi wasm go python` |
| D6.10 | Each spec has at least one citation with its `read` value and the 3 sources of PROVENANCE.md used by the oracle (mpmath, numpy, scipy) are cited where used | spec/*.yaml; PROVENANCE.md | grep |

## D7 Tests mean what they say

| id | Statement | Input | SVERIF-2 check |
|---|---|---|---|
| D7.1 | `tools/check_fixtures.py` passes: values.tsv and values_f32.tsv match the MANIFEST sha256, and no fixture was produced by the crate | AGENTS.md 2.3, 2.4 | run the script (it is standard library only) |
| D7.2 | No test in tests/ imports a value computed by the crate as an expected value (route P helpers excluded); expected values come from the fixtures or from route P identities | AGENTS.md 2.4 | read the test helper names only (`grep -n 'fn ' tests/common/mod.rs`) and sample 10 asserts per file |
| D7.3 | No test tolerance is wider than the fixture row `k eps scale` of C9 (16, 32, 64, 128 forward; 256 inverse) | PLAN.md C9 | grep tolerance constants against C9 |
| D7.4 | No test has `#[ignore]` without a reason string | task text D7 | `grep -rn '#\[ignore' tests src capi wasm` |
| D7.5 | Every function of D1.1 has at least one test file that calls it and one error-path test | task text D7 | grep names in tests/ by file name only |
| D7.6 | The fixture file has rows for all 22 functions and for f32 and f64, with the grids of C10 (error rows for every argument) | PLAN.md C10 | `cut -f1 tests/fixtures/values.tsv \| sort \| uniq -c` |
| D7.7 | The inverse rows within `1024 eps` of the largest effectiveness are absent by design (25 in f64, 73 in f32) and D3.7 covers them with new points | PLAN.md C10 | count; new points |
| D7.8 | The mutation run (docs/mutants) states the surviving mutants; SVERIF-2 lists any survivor in a scope function | docs/mutants | read the summary file name and last lines |
| D7.9 | A test that fails without the code of its row (AGENTS.md 3.7): SVERIF-2 deletes the body of 5 sampled functions in a scratch copy and sees test failures | AGENTS.md 3.7 | scratch copy only; the base is not changed |
| D7.10 | `tools/gate.sh` ends with `GATE GREEN` on the base | task text | run the gate with the local temporary folders |
