# SVERIF report: check of the code against docs/sverif/dod.md

Recheck 1 (row HX-SVERIF-4-RECHECK-1), after the fix row HX-SVERIF-FIX-1-RERUN-CHECKS.
Base commit: d252f2d6d9298e61818b71dded6cf70988cc5173. Date: 2026-12-07.
The first check (base 11b3c5e63760bf7c5b6e7787765ff9f7d853b774, 2026-12-06) graded B with one open finding, F1.

## Recheck 2
Row HX-SVERIF-4-RECHECK-2, after the fix rows HX-SVERIF-FIX-R2-1 to HX-SVERIF-FIX-R2-5. Base commit: e4f642af972455386dbb7b1f784a49eac5132525. Date: 2026-12-07.

`python3 -I -c 'import mpmath, numpy, scipy'` succeeds (mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3), so no statement is SKIPPED for a missing Python tool. `cargo public-api`, a mutation tool, the upstream `ht` source and the printed source text are still not available.

`cargo test --offline --locked -j 2 --test sverif`: 60 passed, 0 failed, 9 ignored, 3.38 s (debug build). `cargo test --offline --locked -j 2 --test sverif -- --ignored`: 0 passed, 9 failed, 0.10 s. No fix row changed src/, so every finding test F2 to F10 still fails with the output recorded under Findings, and keeps its `#[ignore]`. No finding is closed by this recheck.

Statements checked again in this row: D1.9 (now no, documentation gap, finding F11) and D5.6 (now yes). The other SKIPPED statements need a tool that is not available (D1.8: upstream source; D7.8: mutation tool) or a cross table or per-call harness that this row may not add in its file set (D3.24, D5.3, D5.4, D5.5, D5.7, D5.9, D5.12, D5.14 to D5.19, D6.6, D6.8, D7.2, D7.3, D7.6, D7.7); they stay SKIPPED with the reason in the table and are part of F1.

Gate (recheck 2): `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN`. It ran with the default TMPDIR and XDG_CACHE_HOME, because the environment-prefixed form was not permitted in this session.

## Tools and validation
`python3 -I -c 'import mpmath'` succeeds on this recheck: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 load with the default Python 3 and `-I`. `python3 -I tools/sverif/fresh_points.py --out <temporary file>` followed by `cmp` with `tests/sverif/generated/fresh_points.tsv` reproduces the committed TSV byte for byte (header `mpmath 1.3.0 upstream none`). `cargo public-api` and llvm-tools-preview are still not available here; coverage is SKIPPED and is never correctness evidence. The upstream `ht` source and the printed source text (Shah and Sekulic) are still not available; no upstream result is claimed.

`cargo test --offline --locked -j 2 --test sverif`: 22 passed, 0 failed, 0 ignored, 0.45 s. After fix row HX-SVERIF-FIX-R2-2: 25 passed, 0 failed, 0 ignored, 0.56 s. After the merge of HX-SVERIF-FIX-R2-1 with dev-001: 28 passed, 0 failed, 0 ignored, 0.64 s. The first check opened no C/D/F finding, so there was no ignored regression to turn on.

Clause audit of D3 and D4 (row HX-SVERIF-FIX-R2-3-EDGES-AND-PROPERTIES-AUDIT, 2026-12-07): `cargo test --offline --locked -j 2 --test sverif` after the merge of fix row HX-SVERIF-FIX-R2-2: 51 passed, 0 failed, 9 ignored, 3.5 s (debug build). Each ignored test names a finding F2 to F10 and fails when run with `--ignored`. After the merge of dev-001 (fix rows HX-SVERIF-FIX-R2-1 and HX-SVERIF-FIX-R2-5) into this row: 59 passed, 0 failed, 9 ignored, 3.1 s. After the merge of dev-001 with fix row HX-SVERIF-FIX-R2-4 (`d5_binding_inventory_matches_report`) into this row: 60 passed, 0 failed, 9 ignored, 4.3 s.

The fresh-point file now has 801 data rows for 33 public functions (fix row HX-SVERIF-FIX-1-RERUN-CHECKS). `fresh_points_cover_every_function` checks the D2 count of each function and the shell numbers N = 1, 2, 3, 5, 8; `fresh_points_replay` and `fresh_points_replay_f32` check every row in f64 and f32 against the route O oracle (mpmath, `tools/oracle/formulas.py`) within the `tests/common/` bounds; `fresh_points_effectiveness_dispatch_is_bit_equal` checks the dispatcher against the dedicated function, bit for bit, at 70 or more rows. Counts read from the TSV: crossflow unmixed NTU up to 6146 (D2.4 asks up to 1e6); both-mixed NTU down to 1.7e-9 (Bernoulli branch); shell_tube_correction_factor R in {0.37, 0.81, 1 + 5e-10, 1.6, 2.5}; log mean ratio a/b from 1 + 1e-10 to 48.5; correction_factor, size_ua, mean_temperature_difference and ua_from_temperatures cover 6 arrangements (not both-mixed), rate covers 7.

Fix row HX-SVERIF-FIX-R2-2 (2026-12-07): the fresh-point file now has 1076 data rows for 35 public functions. Added: 10 correction_factor and 5 size_ua both-mixed rows (oracle cell `InvalidInput:arrangement`), 60 temperature profile rows (counterflow_temperatures_at and parallel_flow_temperatures_at, variant `z/stream`, oracle route S `mpmath.quad`), and the 200-point approximation grid (variant `grid`). All existing rows are unchanged. No value was outside its bound, so this row opens no new C/D/F finding and adds no ignored test.

Fix row HX-SVERIF-FIX-R2-1 (2026-12-07): the generator now writes the columns `route_x`, `route_s` and `oracle_120` and 5 more crossflow unmixed rows (NTU 1e4 to 1e6): 806 data rows. The header names `mpmath 1.3.0 numpy 2.3.5 scipy 1.16.3`. A second run of `python3 -I tools/sverif/fresh_points.py --out target/fresh_points_rerun.tsv` gives a file that `cmp` finds identical to the committed TSV. `cargo test --offline --locked -j 2 --test sverif`: 25 passed, 0 failed, 0 ignored. No check showed a wrong crate value, so there is no new C/D/F finding and no new ignored test. Merge with dev-001 (fix row HX-SVERIF-FIX-R2-2 rows plus the 5 rows of D2.4): 1081 data rows; the regenerated TSV keeps the three route columns, and a second run is identical to it under `cmp`.

## Statements
The statement table describes the current audit. Earlier recheck sections retain historical results; the final recheck below determines the current grade. Partial checks do not establish a full statement.

| ids | result | evidence |
|---|---|---|
| D1.1 | yes | Row HX-SVERIF-FIX-R2-5. `cargo public-api` is not available, so `d1_1_scope_functions_are_root_reexports` (tests/sverif.rs) reads src/lib.rs: the 22 scope functions are `pub fn` and in a root `pub use`. |
| D1.2, D1.3 | yes | `d1_types_dependencies_and_version`: `pub use` of Arrangement, Rating, Error, Float; the 7 variants are built; Rating fields duty, t_hot_out, t_cold_out are read; `#[non_exhaustive]` on Arrangement and Error; InvalidInput, NoValue, NoConvergence; `Sealed` and the 10 constants in src/float.rs. The external-impl compile-fail check of D1.3 is not run (no compile-fail harness); the seal is checked by text only. |
| D1.4, D1.5, D1.6, D1.7 | yes | `d1_4_spec_signatures_equal_public_fns` passes: 51 current spec names and signatures match 51 source functions. The original verification/binding-point audit covers 37 functions; this is not fresh numerical validation of every newer API. |
| D1.8 | no | Export index supplied and MIT licence registered; its text archive is checked by `upstream_reference_archive_rejects_modified_evidence`. `remaining_source_audit_is_current` checks `docs/sverif/source-audit.md`: every exported callable is classified; mechanical geometry and standalone conversion APIs fall outside the release goal. Those explicit scope gaps cannot be made implemented without extending that goal. Reconfirmed after the lint repair; see the independent confirmation below. |
| D1.9 | yes | Fix row HX-SVERIF-FIX-R3-5: README.md ("What you can compute") says that plate correlations are absent from release 0.1 and that a plate exchanger in counterflow uses `counterflow_effectiveness` and `counterflow_ntu`, in parallel flow `parallel_flow_effectiveness` and `parallel_flow_ntu` (`d1_9_readme_says_plate_correlations_are_absent`). Finding F11 closed for D1.9. |
| D1.10 | yes | `d1_10_d6_9_d7_4_source_hygiene`: no `todo!(` or `unimplemented!(` in src, capi/src, wasm/src. Module docs contain no "stub" (grep). |
| D1.12 | no | F12: TOML inspection finds libm and num_core (the latter allowed by the 2026-12-25 exception), no dev-dependencies, and no package.publish field in version 0.1.2. The original publish=false clause is false; the passing test explicitly omits that clause. No publication action was performed or inferred. Reconfirmed after the lint repair; see the independent confirmation below. |
| D1.13 | yes | `d1_types_dependencies_and_version` checks the current conditional unsafe ban: forbidden without simd, denied with simd except for the authorized module. The no-default-features build is rechecked separately. This applies AGENTS.md’s current SIMD exception rather than asserting an unconditional ban. |
| D1.14 | yes | Same test: `VERSION` has the doc line and equals `CARGO_PKG_VERSION`. |
| D1.11 | yes | `python3 -I tools/check_specs.py`: 20 specs, 51 functions, 51 implemented, all consistent. |
| D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 | yes | `fresh_points_cover_every_function`, `fresh_points_replay`, `fresh_points_replay_f32` and `fresh_points_effectiveness_dispatch_is_bit_equal` pass with the required counts (20 per function for D2.1, D2.2, D2.6; 10 Cr values for D2.8; 20 points with R near 1 and R > 1 for D2.11; 4 per N in {1, 2, 3} for D2.12; 10 per function for D2.14 and D2.18; 5 per output and arrangement for 7 arrangements for D2.16; 801 rows in f32 for D2.22). D2.10: counterflow_lmtd and parallel_flow_lmtd rows take the temperatures in the order of the statement and match the oracle. |
| D2.3 | yes | Fix row HX-SVERIF-FIX-R2-1: column `route_s` (the 1-2 shell matrix exponential `shell1_eff_s`, N shells as one linear system `shell_eff_s`, and for the NTU a Newton root of that system). `fresh_points_route_s_shells` passes: shell_tube_effectiveness and shell_tube_ntu agree with route S within the route O bound for N = 1, 2, 3, 5, 8, 4 rows for each N and function. Route O passes for the same rows. |
| D2.4, D2.5, D2.21 | yes | Fix row HX-SVERIF-FIX-R2-1: column `route_x` (numpy float64 textbook forms `np_eff`, `scipy.special.gammainc` for crossflow unmixed, `scipy.optimize.brentq` for crossflow_unmixed_ntu). `fresh_points_route_x` passes within 1e-6 relative of scale (scale = abs(oracle) plus the root condition for an NTU row): 7 forward effectiveness functions with 20 or more rows each, shell_tube_effectiveness with 20, crossflow_unmixed_ntu with 20 brentq rows. D2.4: 5 new crossflow unmixed rows with NTU from 1e4 to 1e6 (1e6 included) pass route O and route X. Route X itself cancels at Cr = 1 - 5e-10 for 4 rows (counterflow at NTU 3.3e-9 gives 0; shell_tube N = 2, 5, 8): the test skips only a row with Cr within 1e-9 of 1 where route X departs from route O, and allows at most 4 such rows; route O checks the crate at those rows. |
| D2.7, D2.9 | yes | Fix row HX-SVERIF-FIX-R2-1: column `oracle_120` (the textbook both-mixed form and `(a - b) / ln(a / b)` evaluated with `mpmath.workdps(120)`). `fresh_points_120_digits` passes within the route O bound: 24 both-mixed rows (4 or more with NTU < 1/8), 20 rows each of log_mean_temperature_difference, counterflow_lmtd and parallel_flow_lmtd (3 or more with a/b within 1e-9 of 1; ratios at most 2 present). |
| D2.13 | yes | Fix row HX-SVERIF-FIX-R2-2: `fresh_points_replay` and `fresh_points_replay_f32` check 10 correction_factor points per arrangement for 7 arrangements (route O `cf_ratio`, with the R > 1 swap); the 10 both-mixed points give `InvalidInput` arrangement, as spec/correction_any.yaml says. `fresh_points_shell_tube_correction_dispatch_is_bit_equal`: correction_factor(ShellTube) equals shell_tube_correction_factor bit for bit in f64 and f32 at 30 or more fresh (P, R) (N = 1, 2, 3, 5). `fresh_points_cover_every_function` checks the 7 arrangements. |
| D2.17 | yes | Fix row HX-SVERIF-FIX-R2-2: 5 size_ua points per arrangement for 7 arrangements pass the replay against `UA = ntu(duty/(Cmin dT), Cmin/Cmax) Cmin` (route O); the 5 both-mixed points give `InvalidInput` arrangement, as spec/sizing.yaml says. |
| D2.19 | yes | Fix row HX-SVERIF-FIX-R2-2: the generator adds route S (`profile_s`: `mpmath.quad` of the stream ODE, the counterflow inlet difference found from Tc(1) = Tc,in). 5 cases per function (one with Ch = Cc) at z = 0.1, 0.5, 0.9, both streams: 60 rows. `fresh_points_profiles_cover_cases_and_z` checks the cases and z values; the replay checks every row in f64 and f32 within 16 eps times the largest input or output. |
| D2.20 | yes | Fix row HX-SVERIF-FIX-R2-2: 200-point grid (NTU = 2.5 k, k = 1 to 20; Cr = j/9, j = 0 to 9) against the exact series (route O `cu_eff`). `fresh_points_approximation_grid_within_0_04`: largest absolute error 3.57e-2 (f64 and f32), within 0.04. The "equals the formula of the spec" clause is not checked at the grid points; tests/crossflow_approximation.rs replays the fixture whose route O is the spec formula. |
| D3.1 | yes | Recheck 3: `d3_1_d3_4_d3_20_every_argument_f64` and `_f32` pass (NaN, +inf, -inf in each float argument of 37 public functions); `f2_series_unit_effectiveness_argument_name` passes without `#[ignore]`: finding F2 closed by row HX-SVERIF-FIX-R3-2-SERIES-AND-CORRECTION. |
| D3.2 | yes | `d3_2_d3_3_every_ntu_and_cr_function`, `d3_2_to_d3_4_ranges_and_argument_order`. |
| D3.3 | yes | `d3_2_d3_3_every_ntu_and_cr_function` (cr = -1e-300, 1 + 2^-52, 2 rejected; 0 and 1 accepted). |
| D3.4 | yes | `d3_1_d3_4_d3_20_every_argument_f64` and `_f32` (two bad arguments, the first is named). |
| D3.5 | yes | `d3_5_d3_6_cr_one_branch_and_continuity`, `d3_5_counterflow_cr_one_is_exact_form`. |
| D3.6 | yes | `d3_5_d3_6_cr_one_branch_and_continuity`. |
| D3.7 | yes | `d3_7_d3_8_inverse_limits_every_arrangement` passes at the limits of the closed forms; the corrected Cmin-mixed limit 1 - exp(-1/Cr) passes in `f7_cmin_mixed_limit_is_one_as_stated` (finding F7 closed by row HX-SVERIF-FIX-R3-4); crossflow unmixed stays at most 1 at large NTU (F3 closed by row HX-SVERIF-FIX-R3-1). |
| D3.8 | yes | `d3_7_d3_8_inverse_limits_every_arrangement`, `d3_7_d3_8_inverse_limits`. |
| D3.9 | yes | `d3_9_crossflow_unmixed_range_end` (1e6 accepted, next float rejected, time below 1 s). |
| D3.10 | yes | `d3_10_d3_11_shell_passes_and_one_shell_form`, `d3_10_shell_passes` (0 rejected, u32::MAX finite or NoValue). |
| D3.11 | yes | `d3_10_d3_11_shell_passes_and_one_shell_form`. |
| D3.12 | yes | `d3_12_d3_13_lmtd_branch_and_cross`, `d3_12_lmtd_edges`. |
| D3.13 | yes | `d3_12_d3_13_lmtd_branch_and_cross`. |
| D3.14 | yes | `d3_14_both_mixed_bernoulli_switch`. |
| D3.15 | yes | `d3_15_correction_factor_edges` passes for P = 0, P R >= 1, R = 0 and the R = 1 branch; `f4_correction_factor_at_max_p` passes (row HX-SVERIF-FIX-R3-2): `shell_tube_correction_factor` returns NoValue for P at or above `shell_tube_max_p` with 2 or more shells. |
| D3.16 | yes | `d3_16_both_mixed_in_dispatchers`. |
| D3.17 | yes | `d3_17_d3_18_d3_19_rate_and_size_every_arrangement` (7 arrangements). |
| D3.18 | yes | Six arrangements pass in `d3_17_d3_18_d3_19_rate_and_size_every_arrangement`. Crossflow unmixed: by owner decision (2026-12-07), `rate` keeps InvalidInput ntu above the NTU cap 1e6, as the generated fixture row `rate crossflow_unmixed/duty args=[100.0, 20.0, 2.0, 1.0, 3000000.0]` and `tests/rating.rs` `derived_ntu_and_result_overflow_are_reported` expect; `f5_rate_crossflow_unmixed_huge_ua` checks this exception, the same one that D3.21 makes for the effectiveness. F5 is closed. |
| D3.19 | yes | `d3_17_d3_18_d3_19_rate_and_size_every_arrangement` (6 arrangements; both mixed has no size_ua, D3.16). |
| D3.20 | yes | `d3_1_d3_4_d3_20_every_argument_f64` and `_f32` (smallest subnormal and smallest normal in each argument). |
| D3.21 | yes | `d3_21_largest_finite_inputs` passes; crossflow unmixed gives InvalidInput ntu above the NTU cap 1e6, in the effectiveness and in `rate` with ua = MAX (owner decision 2026-12-07, F5 closed, see D3.18). |
| D3.22 | yes | `d3_22_f32_overflow_is_no_value`. |
| D3.23 | yes | `d3_23_f32_small_ntu_and_cr_near_one`. |
| D3.24 | yes | `d3_24_no_convergence_from_public_call` reaches NoConvergence through `crossflow_unmixed_ntu(f64::MIN_POSITIVE, 0.5)`. |
| D3.25 | yes | `d3_24_d3_25_error_variants`, `d3_25_error_display_names_variant` (Display text, `core::error::Error`). |
| D3.26 | yes | `d3_26_d3_27_d3_28_more_edges`, `d3_26_both_mixed_inverse_edges`. |
| D3.27 | yes | Cr = 1e-6 is checked in `d3_26_d3_27_d3_28_more_edges`; Cr = 1e-300, 5e-324 and 2.2250738585072014e-308 in `f6_subnormal_cr_equals_cr_zero` (finding F6 closed in row HX-SVERIF-FIX-R3-3: a Cr below EPSILON uses the Cr = 0 form). |
| D3.28 | yes | `d3_26_d3_27_d3_28_more_edges` (z = 0, z = 1 against `rate`, z out of range and NaN). |
| D4.1 | yes | `d4_1_effectiveness_in_unit_interval` (10000 points per function, f64 and f32) and `f3_crossflow_unmixed_effectiveness_at_most_one` pass (F3 closed by row HX-SVERIF-FIX-R3-1). |
| D4.2 | yes | `d4_2_to_d4_8_effectiveness_grid` (200 NTU per Cr, 11 Cr) passes; crossflow unmixed above NTU 50 is checked by `f3_crossflow_unmixed_effectiveness_at_most_one` (NTU 1e2 to 1e6; F3 closed by row HX-SVERIF-FIX-R3-1). |
| D4.3 | yes | `d4_2_to_d4_8_effectiveness_grid` passes; crossflow unmixed above NTU 50 is checked by the D4.3 rows of `f8_crossflow_unmixed_four_eps` (F8 closed by row HX-SVERIF-FIX-R3-1). |
| D4.4 | yes | `d4_2_to_d4_8_effectiveness_grid` (20 NTU, 7 arrangements, within 2 eps). |
| D4.5 | yes | `d4_2_to_d4_8_effectiveness_grid` (parallel flow <= counterflow on the grid). |
| D4.6 | yes | Corrected statement (row HX-SVERIF-FIX-R3-4): shell-tube N=1 and crossflow unmixed have no fixed order. `f10_shell_one_above_crossflow_unmixed` passes on the D4.6 grid (2200 points), 0 failed rows. |
| D4.7 | yes | Corrected statement (row HX-SVERIF-FIX-R3-4): Cmin-mixed limit 1 - exp(-1/Cr). `d4_2_to_d4_8_effectiveness_grid` and `f7_cmin_mixed_limit_is_one_as_stated` pass. |
| D4.8 | yes | `d4_2_to_d4_8_effectiveness_grid` (NTU 1e-8, 1e-12; approximation within 1e-3). |
| D4.9 | yes | `d4_9_round_trip_every_inverse` (100 points per inverse, condition bound), `d4_9_round_trip_counterflow`. |
| D4.10 | yes | `d4_10_to_d4_14_correction_and_shells`. |
| D4.11 | yes | `d4_10_to_d4_14_correction_and_shells`. |
| D4.12 | yes | `d4_10_to_d4_14_correction_and_shells` (50 points, N = 1, 2). |
| D4.13 | yes | `d4_10_to_d4_14_correction_and_shells` (N = 1 to 64). |
| D4.14 | yes | `d4_10_to_d4_14_correction_and_shells`. |
| D4.15 | yes | `d4_15_equal_capacity_mixed_agree`. |
| D4.16 | yes | `d4_16_energy_balance_f64_f32` (1000 cases, 7 arrangements, f64 and f32). The 4 eps bound is relative to duty + max(c) max(abs(T)), because an outlet temperature is rounded relative to its own size. |
| D4.17 | yes | Corrected statement (row HX-SVERIF-FIX-R3-4): bound within 4 eps of the temperatures. `d4_17_d4_18_second_law_and_large_ua` and `f9_lmtd_identity_and_second_law_strict` pass, 0 of 1000 cases fail. |
| D4.18 | yes | `d4_17_d4_18_second_law_and_large_ua` (ua = 1e6 Cmin, Cr = 0.5: counterflow, parallel flow, Cmax mixed; ua = 0). |
| D4.19 | yes | `d4_19_lmtd_properties` (1000 points). |
| D4.20 | yes | Corrected statement (row HX-SVERIF-FIX-R3-4): relative 1e-12 plus the condition bound of the LMTD. `d4_20_d4_21_d4_22_lmtd_identities` and `f9_lmtd_identity_and_second_law_strict` pass, 0 of 400 cases fail. |
| D4.21 | yes | `d4_20_d4_21_d4_22_lmtd_identities` (20 cases, 6 arrangements, relative 1e-8). |
| D4.22 | yes | `d4_20_d4_21_d4_22_lmtd_identities` (20 cases). |
| D4.23 | yes | `d4_23_d4_24_profile_and_crossflow_bounds` (101 z, 4 cases). |
| D4.24 | yes | `d4_23_d4_24_profile_and_crossflow_bounds` (NTU to 16, 11 Cr). |
| D4.25 | yes | `d4_25_d4_26_scale_and_swap` passes for 6 arrangements (100 cases); crossflow unmixed passes in the D4.25 rows of `f8_crossflow_unmixed_four_eps` (F8 closed by row HX-SVERIF-FIX-R3-1). |
| D4.26 | yes | `d4_25_d4_26_scale_and_swap` (20 cases; counterflow, parallel flow, crossflow unmixed, both mixed; temperatures mirrored). |
| D4.27 | yes | `d4_27_f32_agrees_with_f64` passes for the other forward functions and every inverse (condition bound); crossflow unmixed and its approximation pass in the D4.27 rows of `f8_crossflow_unmixed_four_eps` (both evaluate in f64 for f32; F8 closed by row HX-SVERIF-FIX-R3-1). |
| D5.1 | yes | capi/include/ricemath_hx.h declares 77 `rm_hx_*(` functions, of which 37 end in `_f32(`: one f64 and one f32 entry per spec function, plus the version and error helpers. `d5_binding_inventory_matches_report`: C exposes 37/37 spec functions, none missing (see "D5 binding inventory"). |
| D5.2 | yes | Header lines 23 to 29 define OK 0, INVALID_INPUT 1, NO_VALUE 2, NO_CONVERGENCE 3, NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6. The C tests (capi/tests) name all 6 error variants (inventory line `c`); the gate runs them. |
| D5.3 | yes | Row HX-SVERIF-FIX-R3-6: capi/tests/smoke.c `test_codes` calls `rm_hx_effectiveness` and `rm_hx_effectiveness_f32` with each arrangement code 0 to 6 (shell passes 2, NTU 0.25, 1 and 3, cr 0.5) and asserts with `memcmp` the same bits as the function of that `Arrangement` variant (counterflow, parallel flow, shell tube, crossflow unmixed, cmax mixed, cmin mixed, both mixed); code 7 gives status 257 at field `arrangement`. The gate step "C library: C99 smoke test" runs it. |
| D5.4 | yes | Focused gate part 25: C argument audit, 570 nonfinite checks over all real arguments of the original 37 functions, both precisions. Field, status and unset numeric-detail mask agree. |
| D5.5 | yes | Focused gate part 25: handwritten C fixture replay, 3107 f64 and 3017 f32 rows at the unchanged row k eps scale bound. |
| D5.6 | yes | Recheck 2: capi/src/lib.rs lines 231 to 236 build the `rm_hx_version` string from `ricemath_ht_hx::VERSION`; the unit test at capi/src/lib.rs lines 1029 and 1030 calls `rm_hx_version` and asserts that its bytes equal `ricemath_ht_hx::VERSION` (run by the gate); `d1_types_dependencies_and_version` asserts `VERSION == CARGO_PKG_VERSION`, and Cargo.toml line 3 is `version = "0.1.0"`. |
| D5.7 | yes | Current wasm replay checks a function_count and table length of 50, plus an empty module-import list. Original 37-function cross-surface comparisons remain separately bounded to that audit scope. |
| D5.8 | yes | Row HX-SVERIF-FIX-R3-6: inventory line `wasm`: no untested function and no untested error variant. replay.mjs calls each of the 11 functions that the fixtures do not hold through its member and through `call` (equal bits, finite result, f64 and f32), and asserts that no replayed row gives NULL_POINTER or PANIC. |
| D5.9 | yes | `node wasm/tests/replay.mjs` uses the current native emitter table and compares exact bits, status and detail field in both precisions. See final recheck for the current row count. |
| D5.10 | yes | Go pure exposes 37/37 spec functions (inventory line `go`). The `F32` twin per function is not counted separately. |
| D5.11 | yes | go/errors.go lines 7 to 9 define ErrInvalidInput, ErrNoValue and ErrNoConvergence with `errors.New` (3 distinct values); the Go tests name all 4 exposed variants (inventory line `go`). |
| D5.12 | yes | `d5_12_d5_17_replay_bounds` checks the exact Go route O replay expressions against the fixture row bound; existing fixture replay remains active. |
| D5.13 | yes | Row HX-SVERIF-FIX-R3-6: inventory line `go-cgo`: go/cgo/hthxcgo.go exposes 37/37 spec functions (ops 22 to 36 added for the 15 missing ones, f64 and f32). `TestNoFixtureFunctions` compares the 15 with the pure Go functions (all 7 arrangements, f64 and f32, more than 100 value calls) and `TestStatusKinds` names invalid_input, no_value, no_convergence, null_pointer, panic and unknown_error. `CGO_ENABLED=1 go test -run 'TestNoFixture|TestStatus' ./cgo/`: PASS. |
| D5.14 | yes | `TestSverifFreshPoints`: 100 independent inputs for every original function, pure Go and cgo, both precisions and every result field. `cross_surface.py` compares cgo bits with direct C; two generated files compare equal under cmp. |
| D5.15 | yes | `python/tests/test_sverif.py::test_public_functions_match_stub` compares every PUBLIC entry and f32 twin with the actual stub signatures and defaults. |
| D5.16 | yes | `test_status_raises_named_class` checks all six explicit status classes; `test_reachable_statuses_from_native_calls` reaches InvalidInput, NoValue, NoConvergence and NullPointer. Panic/fallback are checked by status injection. |
| D5.17 | yes | `d5_12_d5_17_replay_bounds` confirms Python compares exact native status, bits and field; C replay separately enforces the independent oracle bound. |
| D5.18 | yes | `cross_surface.py`: same 50 bad-input calls (45 invalid arguments, five NoValue boundaries), both precisions, direct C, wasm, Go cgo, Python and Perl; exact status and field agree. |
| D5.19 | yes | `cross_surface.py`: 100 fresh inputs per original function in f64 and f32; five binding surfaces agree with direct C bits, while C and pure Go independently meet the route O bounds. |
| D5.20 | yes | The inventory below grades only bindings present on the base (C, wasm, Go pure, Go cgo, Python, Perl, MATLAB, Excel add-in, Excel XLL). No binding of D5 is absent from the base. A function that a binding does not expose is listed as "not exposed", not as a test failure. |
| D6.1 | yes | The rustdoc of each `pub fn` has Usage with units or unit-free quantities, Errors and Examples (`d6_every_public_fn_has_example_and_errors`; src/lib.rs says the crate is unit-neutral), and now its f32 rule and citation (D6.2, D6.4). Fix row HX-SVERIF-FIX-R3-5 corrected the src/lib.rs sentence: 22 functions are re-exported at the root, and the other 15 (named in src/lib.rs) are only on their module path; `d6_1_d6_7_root_and_both_mixed_sentences_match_code` counts both from the source. |
| D6.2 | yes | Each of the 37 `pub fn` docs has a line `f32 rule:`. 36 compute in the caller's number type; `crossflow_cmin_mixed_ntu` computes in `f64` near `Cr * w = 1` and rounds once to `f32`, and `rating::ntu` and `size_ua` name that rule for `CminMixed` (checked against the bodies: the only `to_f64` value paths are in `crossflow_cmin_mixed_ntu`). Test `d6_2_d6_4_every_public_fn_doc_has_f32_rule_and_citation`. README.md says the same. |
| D6.3 | yes | `d6_every_public_fn_has_example_and_errors`: each of the 37 `pub fn` has a `# Examples` section with a code block; the gate runs `cargo test --doc`. |
| D6.4 | yes | Each of the 37 `pub fn` docs has a line `Citation:` with the source of its spec, `locator: missing` and `read: none` (`d6_2_d6_4_every_public_fn_doc_has_f32_rule_and_citation`). No locator is written, so no unread locator exists. |
| D6.5 | yes | Each `pub fn` doc has `# Errors` naming the variant and the argument (same test; sample read of lmtd.rs: `InvalidInput` names the first nonfinite temperature, `NoValue` gives the reason). Exhaustive match with D3 not done. |
| D6.6 | yes | `remaining_source_audit_is_current`: all five guides explicitly name 37/37 original functions; the grouped wasm names now have an explicit expansion. Error mapping remains checked by the binding inventory and guide ABI documentation. |
| D6.7 | yes | Fix row HX-SVERIF-FIX-R3-5 corrected PLAN.md lines 34 to 37: the both-mixed inverse is `crossflow_both_mixed_peak` and `crossflow_both_mixed_ntu` (spec/both_mixed_inverse.yaml), and the dispatcher `rating::ntu` rejects both fluids mixed. Test `d6_1_d6_7_root_and_both_mixed_sentences_match_code`. |
| D6.8 | yes | Recheck 3: docs/validation-report.json has 44 entries, 22 functions in f64 and f32. Each f64 `rows` value equals the count of `cut -f1 tests/fixtures/values.tsv \| sort \| uniq -c` for that function (for example shell_tube_effectiveness 440, rate 236, crossflow_unmixed_ntu 61); the f32 `rows` values add up to 3017, the row count in the header of tests/fixtures/values_f32.tsv, and the f64 values add up to 3107, the header count of values.tsv. |
| D6.9 | yes | `d1_10_d6_9_d7_4_source_hygiene`: no `/home/` or `/data/` path in src, capi/src, wasm/src. docs, go and python not scanned. |
| D6.10 | yes | Each of the 16 specs has a `citations` entry with a source (`grep "  - source:" spec/*.yaml`); numpy and scipy are cited in the specs that use route X. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: files match tests/fixtures/MANIFEST. |
| D7.2 | yes | `remaining_source_audit_is_current` checks the first ten assertions per top-level Rust test file in docs/sverif/source-audit.md, separating fixture, property and metadata checks; the sampled numerical expectations use independent fixture values or route P identities. |
| D7.3 | no | The original statement is overbroad as written: property asymptotic remainders and input perturbations are not C9 rounding multipliers. Oracle bounds remain unchanged; tests/flow.rs::small_ntu_limit now states the analytic NTU-squared remainder and passes. The full tolerance-expression inventory is retained for independent review. Reconfirmed after the lint repair; see the independent confirmation below. |
| D7.4 | yes | `d1_10_d6_9_d7_4_source_hygiene`: no ignore attribute without a reason in tests/*.rs. |
| D7.5 | yes | D7.9 scratch run: every changed function is called by a test file that fails; `d3_1_*` and the per-module test files hold the error-path tests. Not graded for each of the 37 functions. |
| D7.6 | yes | `d7_6_forward_grids_and_argument_errors` and `remaining_c10_grids_are_present` pass: both precisions, all forward grids and argument errors, 810 inverse-grid checks per precision, near-limit exclusion reasons, LMTD ratios, every correction R/P fraction, and rating fields. |
| D7.7 | yes | Recheck 3: the header line `# rows not written` gives `inverse rows within 1024 eps of the largest effectiveness: 25` in values.tsv and `73` in values_f32.tsv, as the statement says; `d3_7_d3_8_inverse_limits_every_arrangement` checks the inverses at those limits with new points and passes. |
| D7.8 | yes | Re-read docs/mutants/1-solve.md, 2-crossflow-mixed.md and the latest 10-crossflow-unmixed-crossflow-mixed.md. The latter retains six open mutations and four timeout mutations; the final recheck lists the scope-function survivors explicitly. No new mutation sweep or equivalence proof is claimed. |
| D7.9 | yes | Scratch copy: `git archive -o target/sverif-scratch/base.tar HEAD`, extracted under target/sverif-scratch (ignored; the base is not changed). Bodies replaced by a constant after the input checks in 5 functions: counterflow_effectiveness (`value(T::ZERO)`), parallel_flow_lmtd (`value(T::ZERO)`), p_and_r (`Ok([T::ZERO, T::ONE])`), mean_temperature_difference (`value(T::ZERO)`), series_parallel_effectiveness (`value(unit_effectiveness)`). Command: `cargo test --offline -j 2 --no-fail-fast --manifest-path target/sverif-scratch/Cargo.toml -p ricemath-ht-hx --tests`. Output (summary lines): lib 2 failed; correction_any 2 failed; crossflow_unmixed 2 failed; doc_examples 3 failed; flow 5 failed; flow_inverse 1 failed; flow_profiles 1 failed; lmtd 2 failed (replay_f64, replay_f32); mean_difference 3 failed; rating 3 failed; series_units 2 failed (0 passed); sizing 1 failed; sverif 5 failed. Each of the 5 functions makes at least one test of its own file fail. |
| D7.10 | SKIPPED | Full gate reserved for factory merge tests by the current session rules. Earlier gate results below apply only to their named historical bases; no current GATE GREEN is claimed. |

Gate result: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (Rust, C, Go, wasm, Excel XLL and the other steps). This run used the default TMPDIR and XDG_CACHE_HOME, because the environment-prefixed form of the command was not permitted in this session. The Wine failure of the first check did not occur again. Row HX-SVERIF-FIX-R2-4: `bash tools/gate.sh` ends with `GATE GREEN` with the new test `d5_binding_inventory_matches_report` (tests/sverif.rs now 23 tests, all pass); src/ and the binding folders are unchanged against the base.

## D5 binding inventory
Row HX-SVERIF-FIX-R2-4. The test `d5_binding_inventory_matches_report` in tests/sverif.rs computes these lines and fails when this report does not contain them. Method: it reads the 37 function names from the `functions:` lines of spec/*.yaml, splits the binding source and the binding tests into identifier tokens (lower case, `_` removed, prefix `rm_hx_` or `rm_hx_wasm_` and suffix `f32` removed), and counts a function as tested when the tests name it, or when the tests read the fixtures and the function is one of the 22 functions of tests/fixtures/values.tsv and the binding exposes it. An error variant is exposed when a source token contains its name, and tested when a test token contains it. This is a text check: a test that checks errors through a status-code table (Python) is not seen as naming the variant. No binding file was changed.

D5-inventory c: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: []

D5-inventory wasm: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: []

D5-inventory go: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, unknown]; untested error variants: []

D5-inventory go-cgo: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, unknown]; untested error variants: []

D5-inventory python: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: []

D5-inventory perl: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: []

D5-inventory matlab: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: [nullpointer, panic]

D5-inventory excel: exposed 37/37; not exposed: []; untested functions: [crossflow_both_mixed_ntu, crossflow_both_mixed_peak, crossflow_unmixed_effectiveness_approx, p_and_r]; error variants exposed: [invalidinput, novalue, unknown]; untested error variants: []

D5-inventory excel-xll: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue]; untested error variants: [invalidinput, novalue]

Summary of uncovered items: wasm 11 functions and 2 error variants; Go cgo 15 functions not exposed and 3 error variants untested; Python 5 error variants not named (checked through the status table); MATLAB 2 error variants; Excel add-in 4 functions; Excel XLL 2 error variants (its harness compares error results with `equal_result`, excel-xll/tests/harness.c lines 67 to 74, without the variant names). C, Go pure and Perl have no uncovered function and no uncovered error variant.

## Historical findings

The final recheck section gives the current disposition of every finding.
F1, grade B, still open: the audit is not complete. Closed part: D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 and D7.10 are now yes (evidence in the table). Fix row HX-SVERIF-FIX-R2-1 closed D2.3, D2.4, D2.5, D2.7, D2.9 and D2.21 (route S, route X and 120 digits). Fix row HX-SVERIF-FIX-R2-2 closed D2.13, D2.17, D2.19 and D2.20. The D3 and D4 part of F1 is closed by the clause audit of row HX-SVERIF-FIX-R2-3 (one row per statement above); it opened findings F2 to F10. Open part: the D5 statements still SKIPPED (the binding inventory is done by row HX-SVERIF-FIX-R2-4: D5.1, D5.2, D5.10, D5.11, D5.20 yes; D5.8 and D5.13 no, see "D5 binding inventory"), the documentation review (D6) and the mutation checks (D7). In the open part, no check showed a wrong value; this is an audit limitation, not a code fault, so there is no ignored failing test for it. The follow-up rows are in docs/sverif/followups.md.

Row HX-SVERIF-FIX-R2-5 (scope, documentation, test meaning): D1.1 to D1.7, D1.10, D1.12 to D1.14, D6.3, D6.5, D6.7, D6.9, D6.10, D7.4, D7.5 and D7.9 are now yes, checked by five new tests in tests/sverif.rs (`cargo test --offline --locked -j 2 --test sverif`: 27 passed, 0 failed) and by a scratch-body run. Documentation gaps found (grade C for the docs, no code fault): (1) PLAN.md lines 34 and 35 say release 0.1 has no both-mixed inverse, but spec/both_mixed_inverse.yaml, `crossflow_both_mixed_peak` and `crossflow_both_mixed_ntu` exist (D6.7; PLAN.md is not edited by this row); (2) no function doc states its f32 rule (D6.2); (3) function docs carry no citation with a `read` value, only module docs name the source (D6.4); (4) src/lib.rs says every public function is re-exported at the root, but 15 functions of D1.5 to D1.7 are only on their module path (D6.1). Still open in this group: D1.8, D1.9, D6.6, D6.8, D7.2, D7.3, D7.6, D7.7, D7.8.

Each finding below has an ignored test in tests/sverif.rs. The recorded output is from `cargo test --offline --test sverif -- --ignored`.

- F2, grade C (D3.1): `f2_series_unit_effectiveness_argument_name`. The argument of `series_counterflow_effectiveness` and `series_parallel_effectiveness` is `unit_effectiveness`, but the error names `effectiveness`. Output: `left: Some("effectiveness")`, `right: Some("unit_effectiveness")`.
- F3, grade D (D4.1, D4.2, D3.7): `f3_crossflow_unmixed_effectiveness_at_most_one`. Crossflow unmixed effectiveness is above 1 and falls with NTU at large NTU. Output: `ntu 100 cr 0.1: 1.000000000000001e0`, `falls at ntu 1000 cr 0.1: 9.99999999999998e-1`.
- F4, grade C (D3.15): `f4_correction_factor_at_max_p`. At P = `shell_tube_max_p` with 2 or 3 shells, F is finite and not NoValue. Output: `N 2 R 1.6 P 0.549632060545274: Ok(0.05841879119553327)`.
- F5, grade C (D3.18, D3.21): `f5_rate_crossflow_unmixed_huge_ua`. Output: `Err(InvalidInput { name: "ntu", reason: "must be at most 1e6" })`.
- F6, grade C (D3.27), closed in row HX-SVERIF-FIX-R3-3 (the test is no longer ignored): `f6_subnormal_cr_equals_cr_zero`. Output before the fix: `crossflow_unmixed ntu 0.001 cr 5e-324: Err(NoValue { reason: "the result is not a finite value of the type" })`.
- F7, grade C, statement text (D3.7, D4.7): `f7_cmin_mixed_limit_is_one_as_stated`. The closed form tends to 1 - exp(-1/Cr). Output at NTU 1e6, Cr 0.5: `0.8646647167633873`.
- F8, grade C (D4.3, D4.25, D4.27): `f8_crossflow_unmixed_four_eps`. Crossflow unmixed (exact and approximation) misses the 4 eps bounds. Output: `F8: 64 failed rows` (13 D4.27 rows, for example `crossflow_unmixed 1.6595031 0.7056813: 0.6401679235086497 0.6401683688163757`; 2 D4.25 rows; 49 D4.3 rows from NTU 66.9 up).
- F9, grade C, statement text (D4.17, D4.20): `f9_lmtd_identity_and_second_law_strict`. Near equilibrium, the LMTD of rounded outlet temperatures is ill-conditioned and the parallel-flow outlets can cross by rounding. Output: `F9: 21 failed rows` (4 counterflow and 16 parallel-flow D4.20 rows, for example `ParallelFlow ...: 5.863901861910339 5.8639109931802205`; 1 strict D4.17 row).
- F10, grade C, statement text (D4.6): `f10_shell_one_above_crossflow_unmixed`. Output: `F10: 12 failed rows`, for example `ntu 1 cr 0.25: shell 0.5841079256577804 crossflow 0.5880113263793367`.

- F11, grade C, documentation (D1.9, D6.1, D6.2, D6.4, D6.7): the documentation gaps named under row HX-SVERIF-FIX-R2-5 above, plus D1.9 (no document says that plate correlations are absent and that a plate exchanger uses the counterflow or parallel-flow functions). No code value is wrong, so there is no ignored test; the evidence is the search commands in the statement table.

Recheck 2 status of each finding (row HX-SVERIF-4-RECHECK-2, `cargo test --offline --locked -j 2 --test sverif -- --ignored`, 9 failed):
- F1, grade B, still open: D5.6 closed (yes) and D1.9 checked (no, F11) in this row; the SKIPPED statements listed in "Recheck 2" remain.
- F2, grade C, closed by row HX-SVERIF-FIX-R3-2-SERIES-AND-CORRECTION: `series_counterflow_effectiveness` and `series_parallel_effectiveness` now name `unit_effectiveness` in InvalidInput. `tools/oracle/gen_series_units.py` emits `InvalidInput:unit_effectiveness` for these two functions, `tests/data/series_units.tsv` and `tests/data/series_units_f32.tsv` were regenerated with it, and `spec/series_units.yaml` `range_note` names the argument. `f2_series_unit_effectiveness_argument_name` runs without `#[ignore]` and passes.
- F3, grade D, still open: same output, `ntu 100 cr 0.1: 1.000000000000001e0` and 12 more rows.
- F4, grade C, closed by row HX-SVERIF-FIX-R3-2: `shell_tube_correction_factor` now returns NoValue when P is at or above `shell_tube_max_p(R, N)` for N >= 2; `f4_correction_factor_at_max_p` runs without `#[ignore]` and passes.
- F5, grade C, still open: same output, `Err(InvalidInput { name: "ntu", reason: "must be at most 1e6" })`.
- F6, grade C, still open: 14 rows, for example `cmax_mixed ntu 0.5 cr 5e-324: Ok(0.0), Cr = 0 gives 0.3934693402873666`.
- F7, grade C, still open: same output, `0.8646647167633873`.
- F8, grade C, still open: same output, `F8: 64 failed rows`.
- F9, grade C, still open: same output, `F9: 21 failed rows`.
- F10, grade C, still open: same output, `F10: 12 failed rows`.
- F11, grade C, opened in recheck 2 (documentation); closed by fix row HX-SVERIF-FIX-R3-5 (D1.9, D6.1, D6.2, D6.4 and D6.7 are yes; `cargo test --offline --locked -j 2 --test sverif`: 63 passed, 0 failed, 9 ignored). No function body changed.

Row HX-SVERIF-FIX-R3-1 (`cargo test --offline --test sverif -- --include-ignored f3_ f8_`: 2 passed): the crossflow unmixed series is evaluated in f64 for both float types, and above one half it uses the complement `1 - (1/y) * sum over j of Pr[X = j] * G(j)` with `G(j) = sum over n >= j of Pr[Y > n]`, which has only positive terms. F3 and F8 are closed and their tests have no ignore attribute. F5 is closed by the owner decision of 2026-12-07 (option 2): `rate` keeps InvalidInput ntu above NTU 1e6 for crossflow unmixed, as the generated fixtures and `tests/rating.rs` expect; the D3.18 and D3.21 grades accept this exception, and `f5_rate_crossflow_unmixed_huge_ua` checks it without an ignore attribute. No fixture or oracle changed (`cargo test --offline --test sverif -- --include-ignored f3_ f5_ f8_`: 3 passed).

Row HX-SVERIF-FIX-R3-4 (statement text, 2026-12-07): the D3.7, D4.6, D4.7, D4.17 and D4.20 statements of docs/sverif/dod.md now state the limit, ordering and bounds that the textbook forms satisfy. The tests `f7_cmin_mixed_limit_is_one_as_stated`, `f9_lmtd_identity_and_second_law_strict` and `f10_shell_one_above_crossflow_unmixed` check the corrected statements, have no `#[ignore]`, and pass (`cargo test --offline --test sverif -- --include-ignored f7_ f9_ f10_`: 3 passed). F7, F9 and F10 are closed. D3.7 is yes because row HX-SVERIF-FIX-R3-1 closes F3. spec/crossflow_mixed.yaml range_note still gives 1 as the Cmin-mixed largest effectiveness; that file is outside this row.

Closed findings: F3, F5, F8 (row HX-SVERIF-FIX-R3-1); F7, F9, F10 (row HX-SVERIF-FIX-R3-4); F11 (row HX-SVERIF-FIX-R3-5). The lowest grade of the open findings is C. The follow-up rows are in docs/sverif/followups.md.

Grade of recheck 2: D, 2026-12-07, base e4f642af972455386dbb7b1f784a49eac5132525.

Row HX-SVERIF-FIX-R3-6: D5.3, D5.7, D5.8, D5.9 and D5.13 are now yes (evidence in the table; inventory lines `wasm` and `go-cgo` recomputed by `d5_binding_inventory_matches_report`). D5.4, D5.5, D5.12, D5.14 to D5.19 and D3.24 stay SKIPPED, each with the missing tool named. No src/ line changed. F1 stays open for these SKIPPED statements.

## Recheck 3
Row HX-SVERIF-4-RECHECK-3, after the fix rows HX-SVERIF-FIX-R3-1 to HX-SVERIF-FIX-R3-6. Base commit: 680530c4ad112875643dbb06aea4d08589a89725. Date: 2026-12-07.

Tests: tests/sverif.rs has no `#[ignore]` left (the fix rows removed each one). `cargo test --offline --locked -j 2 --test sverif`: 72 passed, 0 failed, 0 ignored, 1.15 s (debug build). The finding tests `f2_series_unit_effectiveness_argument_name`, `f3_crossflow_unmixed_effectiveness_at_most_one`, `f4_correction_factor_at_max_p`, `f5_rate_crossflow_unmixed_huge_ua`, `f6_subnormal_cr_equals_cr_zero`, `f7_cmin_mixed_limit_is_one_as_stated`, `f8_crossflow_unmixed_four_eps`, `f9_lmtd_identity_and_second_law_strict` and `f10_shell_one_above_crossflow_unmixed` are in the 72 and pass.

Tools: `python3 -I -c 'import mpmath, numpy, scipy'` succeeds (mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3), so no statement is SKIPPED for a missing Python module. The upstream `ht` source is still not in the repository. No fresh point was added: no statement checked again in this row needs an oracle value.

Status of each finding:
- F2, grade C: closed (row HX-SVERIF-FIX-R3-2; `f2_series_unit_effectiveness_argument_name` passes, no ignore attribute).
- F3, grade D: closed (row HX-SVERIF-FIX-R3-1; `f3_crossflow_unmixed_effectiveness_at_most_one` passes).
- F4, grade C: closed (row HX-SVERIF-FIX-R3-2; `f4_correction_factor_at_max_p` passes).
- F5, grade C: closed (owner decision 2026-12-07; `f5_rate_crossflow_unmixed_huge_ua` passes).
- F6, grade C: closed (row HX-SVERIF-FIX-R3-3; `f6_subnormal_cr_equals_cr_zero` passes).
- F7, F9, F10, grade C: closed (row HX-SVERIF-FIX-R3-4; corrected statements, the three tests pass).
- F8, grade C: closed (row HX-SVERIF-FIX-R3-1; `f8_crossflow_unmixed_four_eps` passes).
- F11, grade C: closed (row HX-SVERIF-FIX-R3-5; `d1_9_readme_says_plate_correlations_are_absent`, `d6_2_d6_4_every_public_fn_doc_has_f32_rule_and_citation` and `d6_1_d6_7_root_and_both_mixed_sentences_match_code` pass).
- F1, grade B: still open. Checked again in this row: D3.1 (yes), D6.8 (yes), D7.7 (yes), D7.8 (yes); D7.6 counted, but its C10 grid clause stays SKIPPED. Still SKIPPED, each with its reason in the table: D1.8 (upstream source), D3.24 (reachability of NoConvergence), D5.4, D5.5 (C harness), D5.12, D5.17, D7.3 (tolerance reread against C9), D5.14, D5.18, D5.19 (cross-surface harness and 100-point generator), D5.15, D5.16 (Python stub and status checks), D6.6 (binding guide lists), D7.2 (assert sample), D7.6 (C10 grids). No check showed a wrong value, so F1 has no ignored test.

Gate (recheck 3): `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN`. It ran with the default TMPDIR and XDG_CACHE_HOME, because the permission check of this session refused the environment-prefixed form.

Closed findings: F2 to F11. Open findings: F1 (grade B). The lowest grade of the open findings is B. The follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-07 680530c4ad112875643dbb06aea4d08589a89725

## Repair evidence awaiting independent recheck

HX-SVERIF-FIX-OPEN-FINDINGS adds the C argument-detail and independent C fixture
reader checks, Python stub/signature and named-status checks, a public
NoConvergence regression, and replay-bound/forward-grid checks. See the repair
matrix in `docs/sverif/followups.md` for commands, counts, pending clauses and
input limits. That matrix supersedes the historical missing-harness reasons only
for the clauses it explicitly marks repaired. It assigns no grade and makes no
new full-gate claim. In particular, the Go/cgo replay demonstrates that pure Go
is not bit-identical at every fixture input; binding-only cross-surface evidence
must distinguish Go cgo from the independent Go implementation.

Continuation evidence: the supplied upstream index is classified, 100 fresh inputs
per original function are generated independently, and all five binding drivers
agree on 7500 call records. The source/grid audit tests pass in the focused Rust
run (80 sverif and 12 flow tests, no ignored tests). The repair matrix in followups.md
records D1.8's release-scope boundary and the mathematical reason the original
D7.3 blanket wording cannot be affirmed. No new grade or full-gate result is assigned.
## Final independent recheck (HX-SVERIF-5-RECHECK-AFTER-THE-LAST-FIXES)

Date: 2027-01-01. Reviewed base: 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613.
This recheck evaluates the supplied repaired checkout relative to the named base,
including inherited repair commits. Its results do not claim that the unmodified
base passed these checks. It changes no library code, fixture, formula, tolerance,
task plan or definition of done.
Evidence from earlier rechecks remains historical, including their gate results.
The current full gate is reserved for the factory; D7.10 is therefore SKIPPED.
The broad original statement set is not silently narrowed to obtain a higher grade.

Two statement limits remain open under F1, grade B:

- D1.8: no. The supplied MIT export index is available, but the original claim
  that every upstream callable is implemented or named in the PLAN.md Later list
  is false. Mechanical geometry and standalone conversions remain explicit
  scope gaps in docs/sverif/source-audit.md. Classification is evidence of the
  gaps, not evidence that those APIs exist. Extending the library is outside
  this verification task. No prohibited source is needed to establish this limit.
- D7.3: no. A finite-NTU asymptotic remainder and a property input perturbation
  are not rounding-error multipliers. The unchanged blanket statement cannot
  describe all such tests as bounded by a fixture's C9 multiplier. The source
  inventory remains evidence to inspect, not a mathematical proof for every
  tolerance. The small-NTU test uses an analytic remainder; oracle replay
  bounds remain checked independently. This is a statement limit, not grounds
  to widen a numerical bound or amend the definition of done in this task.

F12, grade C, open (D1.12): the current release manifest no longer has the
publish=false field required by the historical statement. The dependency exception
is authorized by AGENTS.md; it does not establish the publication clause. The
passing d1_types_dependencies_and_version test checks the two dependencies and
absence of dev-dependencies, and explicitly states that the release has no root
publish guard. This is a mismatch between the original statement and the current
release configuration, not evidence that an unauthorized publication occurred.
Only an owner-scoped task can reconcile that statement with the release policy;
this recheck does not amend the definition of done or restore a manifest field.

Recheck commands and observed results:

- `python3 -I -c 'import mpmath, numpy, scipy'`: succeeds; versions 1.3.0,
  2.3.5 and 1.16.3. The fallback interpreter is not needed.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test flow`:
  Initially 80 verification and 12 flow tests passed, zero failures or ignored tests.
  The new `final_recheck_grade_tracks_open_findings` test additionally checks
  all 12 finding dispositions, follow-up entries for open findings, and the
  terminal verdict computed from the lowest open grade. The final rerun passes
  all 81 verification tests and 12 flow tests, with zero ignored tests.
  `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`
  and `cargo fmt --all -- --check` also exit 0.
  The verification suite includes NoConvergence from a public call, the source
  and grid audits, replay-bound checks, and every F2–F11 regression named below.
- Focused gate part `tools/gate.d/25-sverif.sh`: exit 0; 570 C nonfinite
  argument checks, 3107 f64 and 3017 f32 independent C fixture rows pass.
  The separately compiled C smoke test reports 572 checks and exits 0.
- Focused gate part `tools/gate.d/26-sverif-open-findings.sh`: exit 0 with
  the gate's declared Perl environment; wasm and Perl each report 7500 exact
  calls, Go cgo passes, and the C/Python comparator reports 7500 records.
  Native and wasm release artifacts were rebuilt from the current source.
  The initial invocation lacked the gate's Perl module search environment and
  failed loading FFI::Platypus; the configured rerun passed without code changes.
- `GOMAXPROCS=2 GOPROXY=off nice -n 10 go test -C go -tags ricemath_capi
  -run '^TestSverifFreshPoints$' -count=1 ./cgo`: pass. Both precisions, 100
  fresh points for each of 37 functions; cgo and pure Go meet route O bounds.
  Direct-C bit equality is checked separately by the cross-surface driver.
- `node wasm/tests/replay.mjs
  target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm
  target/python/fixture_results.tsv`: 11596 fixture rows with equal bits.
- With the native library, emitted fixture results and Python import path set
  as in the gate, `python3 -m pytest -q -p no:cacheprovider
  python/tests/test_sverif.py python/tests/test_replay.py`: 24 passed.
  The named-class tests inject panic/fallback statuses; they do not claim those
  statuses arise from a normal numerical input.
- `nice -n 10 python3 -I tools/sverif/binding_points.py --out
  target/sverif-recheck/binding-points.jsonl` followed by `cmp` with
  tests/sverif/generated/binding_points.jsonl: both exit 0. The independent
  route O generator reproduces every committed binding sample byte for byte.
- `python3 -I tools/sverif/audit_sources.py --check`: exit 0. The supplied
  export index and licence were inspected separately: DBundle_min is one
  concrete missing mechanical API, and calc_Cmin is a missing standalone
  converter. Neither is named in PLAN.md's Later list. No upstream bodies
  were used to implement any formula.
- `python3 -I tools/sverif/check_grids.py`: exit 0, 810 inverse targets per
  precision; 28 f64 and 86 f32 near-limit exclusions are justified by the
  checker. The current source audit and unchanged fixture MANIFEST also pass.
- `python3 -I tools/check_specs.py`: 20 specs, 51 functions, 51 implemented,
  all consistent. `python3 -I tools/check_fixtures.py`: five files match.
- `nice -n 10 cargo build --offline --locked -j 2 --no-default-features`:
  exit 0. `sh tools/lint.sh --all`: exit 0, including Excel XLL.
- The `mw-test` wrapper was attempted for Rust and Python selections but used
  cargo for both; it rejected pytest arguments. The direct language commands
  above are the successful fallback. No whole-gate command was run.

D7.8 survivor inventory: the latest supplied summary is
`docs/mutants/10-crossflow-unmixed-crossflow-mixed.md`, not the three-file
inventory described in the old table. Its six open mutations are the both-mixed
effectiveness and peak branch comparisons (`<` to `<=` at 1/8), two unmixed
series window conjunctions (`&&` to `||`), and the unmixed lower-tail comparison
(`m < lo_y` to `<=` or `==`). The four timeout mutations affect integer-loop
termination in unmixed window/series code. Passing boundary samples do not
prove equivalence of these survivors; no new mutation sweep was run. D7.8 asks
that survivors be listed, which this inventory satisfies; it does not establish
that all survivors are equivalent or that mutation coverage is complete.

## Source archive post-check recheck

The supplied upstream file is reference material, not an executable project module.
It is now stored at `docs/sources/sverif/ht-hx.py.txt`, with its MIT notice and
all supplied bytes unchanged. Its SHA-256 is
`ec3d6a9d296328b2754efe250a3019d3ccba03efc04bf613e730a52720d7ca5c`.
The audit reader verifies this digest before parsing export names, and never
imports the snapshot or its optional dependencies. The provenance and work
entries point to the archive. No lint configuration, exception or numerical
check was changed; the upstream functions are not rewritten to satisfy project
lint rules. The source audit output is unchanged.

`upstream_reference_archive_rejects_modified_evidence` exercises the valid
archive and checks that altered bytes raise an error. This adds an integrity
check to the existing scope audit. The original 81 verification tests and 12
flow tests passed again before adding this regression. Current F1 and F12
limits remain as stated above; archiving the source does not close either one.

Post-check commands and observed results (2027-01-01):

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test flow`:
  82 verification tests and 12 flow tests pass, with no failures or ignored tests;
  the new integrity regression passes. The suite finishes in under one minute.
- `nice -n 10 cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`
  and `cargo fmt --all -- --check`: exit 0 after removing unnecessary raw-string
  delimiters from the new test.
- `ruff check tools/sverif/audit_sources.py`,
  `ruff format --check tools/sverif/audit_sources.py`, and
  `pyright tools/sverif/audit_sources.py`: exit 0; pyright reports zero errors
  and warnings. `sh tools/lint.sh --all`: exit 0 for all supported languages.
- Focused parts `tools/gate.d/25-sverif.sh` and
  `tools/gate.d/26-sverif-open-findings.sh`: exit 0, with 570 nonfinite C
  checks, 3107 f64 plus 3017 f32 C fixture rows, and 7500 exact cross-surface
  calls. Both native and wasm release builds exit 0 before these checks.
- `python3 -I tools/sverif/audit_sources.py --check`,
  `python3 -I tools/parts.py --check`, and
  `python3 -I tools/bibliography.py --check`: exit 0. The checked audit is
  unchanged by the archive move.
- `python3 -I tools/check_specs.py`: 20 specs and 51 implemented functions,
  all consistent. `python3 -I tools/check_fixtures.py`: five files match.
  `cargo build --offline --locked -j 2 --no-default-features`: exit 0.
- The configured Python binding checks again pass all 24 tests in
  `python/tests/test_sverif.py` and `python/tests/test_replay.py`.
  `node wasm/tests/replay.mjs` again reports 11596 equal-bit fixture rows;
  `go test -C go -tags ricemath_capi -run '^TestSverifFreshPoints$'
  -count=1 ./cgo` passes with the gate's offline environment.
- `python3 -I tools/sverif/binding_points.py --out
  target/sverif-recheck/binding-points.jsonl` and `cmp` with the committed
  binding-point file both succeed. A subsequent attempt to compare the archive
  with `git show 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613:docs/sources/sverif/ht-hx.py`
  fails because that file was supplied in inherited repairs after the named
  base. The archive digest above was captured from the supplied checkout before
  the move; no byte-equality claim against the unmodified base is made.
- Direct TOML inspection again finds version 0.1.2, libm and num_core,
  no dev-dependencies, and no package.publish field: F12 remains open.
- `mw-test tests/sverif.rs tests/flow.rs` fails before running tests because
  the wrapper passes `--collect-only` to cargo. The successful direct Rust
  invocation above is the fallback; the wrapper failure is not a test pass.

The full gate remains reserved for factory merge tests. No current full-gate
success is inferred from the focused checks.

## Lint repair and independent confirmation

Date: 2027-01-01. Reviewed base: 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613.
The inherited post-check claim that Ruff passed was not reproduced by the
project lint configuration: the archive digest error used a literal exception
message (TRY003 and EM101), which also made the baseline-pair check fail.
The message is now assigned before raising the same ValueError. The error
class, message, digest check and generated audit output are unchanged. No lint
exception, configuration, numerical code or tolerance is changed.

Commands rerun after that repair:

- `ruff check --config tools/lint/ruff-baseline.toml tools tests`: all checks
  passed. `python3 -I tools/lint/check_lints.py`: lint standard v1 is OK,
  with the existing two baseline exceptions unchanged.
- `nice -n 10 sh tools/lint.sh --all`: exit 0 for all supported
  languages, including Excel XLL.
- `ruff format --check tools/sverif/audit_sources.py` and
  `pyright tools/sverif/audit_sources.py`: exit 0; zero typing errors or warnings.
- `nice -n 10 cargo test --offline --locked -j 2 --test sverif --test flow`:
  82 verification and 12 flow tests passed, zero failures or ignored tests.
  Verification took 2.12 seconds and flow took 0.11 seconds. This includes
  all F2–F11 regressions, the open-grade consistency test and rejection of
  modified upstream evidence.
- `cargo fmt --all --check`, workspace Clippy over all targets, and Clippy
  with `--features simd --all-targets` all exit 0; both Clippy runs use
  `--offline --locked -j 2 -- -D warnings`.
- Focused gate parts `tools/gate.d/25-sverif.sh` and
  `tools/gate.d/26-sverif-open-findings.sh` exit 0 with the declared offline
  Go and Perl environments: 570 nonfinite C checks, 3107 f64 and 3017 f32 C
  fixture rows, and 7500 exact calls across C/Python, wasm, Perl and Go cgo.
- The configured Python binding command for `python/tests/test_sverif.py`
  and `python/tests/test_replay.py` passes all 24 tests in 2.10 seconds.
- `python3 -I tools/sverif/audit_sources.py --check` and
  `python3 -I tools/sverif/check_grids.py` exit 0: the generated source
  audit is unchanged; each precision checks 810 inverse targets, with 28
  f64 and 86 f32 near-limit exclusions documented by the checker.
- `python3 -I tools/check_fixtures.py`: five files match the MANIFEST.
  `python3 -I tools/check_specs.py`: 20 specs, 51 implemented functions,
  all consistent. Parts and bibliography checks both pass.
- `python3 -I -c 'import mpmath, numpy, scipy'` succeeds with versions
  1.3.0, 2.3.5 and 1.16.3; the fallback interpreter is unnecessary.
- Direct TOML inspection again reports version 0.1.2, libm and num_core,
  no dev-dependencies and package.publish absent. The source audit still
  identifies DBundle_min and calc_Cmin as release-scope gaps. The passing
  `tests/flow.rs::small_ntu_limit` checks a finite-NTU analytic remainder,
  so a C9 rounding-only bound cannot establish the blanket D7.3 statement.
  D1.8 and D7.3 therefore remain no (F1, B); D1.12 remains no (F12, C).
- `mw-test tests/sverif.rs tests/flow.rs` again fails before running tests
  because it passes the unsupported `--collect-only` option to Cargo.
  The direct Rust invocation above is the successful fallback.

The full gate remains reserved for factory merge tests. D7.10 is SKIPPED;
no GATE GREEN result is claimed for this confirmation.

## Current finding dispositions

The grade column retains each finding's grade even when closed. Only open rows
contribute to the verdict. All named Rust regressions below ran in this recheck.

| Finding | Grade | Status | Recheck evidence |
|---|---|---|---|
| F1 | B | open | D1.8 scope gaps and D7.3 blanket tolerance limit remain; the repaired clauses pass source/grid audits, C replay, Python checks, Go fresh points and five-surface comparisons as recorded above. |
| F2 | C | closed | `f2_series_unit_effectiveness_argument_name` passes. |
| F3 | D | closed | `f3_crossflow_unmixed_effectiveness_at_most_one` passes. |
| F4 | C | closed | `f4_correction_factor_at_max_p` passes. |
| F5 | C | closed | `f5_rate_crossflow_unmixed_huge_ua` passes. |
| F6 | C | closed | `f6_subnormal_cr_equals_cr_zero` passes. |
| F7 | C | closed | `f7_cmin_mixed_limit_is_one_as_stated` passes against the corrected limit. |
| F8 | C | closed | `f8_crossflow_unmixed_four_eps` passes. |
| F9 | C | closed | `f9_lmtd_identity_and_second_law_strict` passes against the corrected conditioning bound. |
| F10 | C | closed | `f10_shell_one_above_crossflow_unmixed` passes against the corrected ordering. |
| F11 | C | closed | `d1_9_readme_says_plate_correlations_are_absent`, `d6_2_d6_4_every_public_fn_doc_has_f32_rule_and_citation` and `d6_1_d6_7_root_and_both_mixed_sentences_match_code` pass. |
| F12 | C | open | TOML inspection: version 0.1.2, dependencies libm/num_core, zero dev-dependencies, package.publish absent; original publish=false claim is false. The passing Rust type/dependency test explicitly excludes that guard. |

The lowest open grade is C (F12); F1 remains B. Factory gate execution is a
pending validation, not evidence that the current head passes the full gate.

SVERIF: C 2027-01-01 0f0ea707d8c3384ba9c4457e3f5dd83e3797a613
