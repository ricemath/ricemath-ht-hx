# SVERIF report: check of the code against docs/sverif/dod.md

Recheck 1 (row HX-SVERIF-4-RECHECK-1), after the fix row HX-SVERIF-FIX-1-RERUN-CHECKS.
Base commit: d252f2d6d9298e61818b71dded6cf70988cc5173. Date: 2026-12-07.
The first check (base 11b3c5e63760bf7c5b6e7787765ff9f7d853b774, 2026-12-06) graded B with one open finding, F1.

## Tools and validation
`python3 -I -c 'import mpmath'` succeeds on this recheck: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 load with the default Python 3 and `-I`. `python3 -I tools/sverif/fresh_points.py --out <temporary file>` followed by `cmp` with `tests/sverif/generated/fresh_points.tsv` reproduces the committed TSV byte for byte (header `mpmath 1.3.0 upstream none`). `cargo public-api` and llvm-tools-preview are still not available here; coverage is SKIPPED and is never correctness evidence. The upstream `ht` source and the printed source text (Shah and Sekulic) are still not available; no upstream result is claimed.

`cargo test --offline --locked -j 2 --test sverif`: 22 passed, 0 failed, 0 ignored, 0.45 s. After fix row HX-SVERIF-FIX-R2-2: 25 passed, 0 failed, 0 ignored, 0.56 s. The first check opened no C/D/F finding, so there was no ignored regression to turn on.

Clause audit of D3 and D4 (row HX-SVERIF-FIX-R2-3-EDGES-AND-PROPERTIES-AUDIT, 2026-12-07): `cargo test --offline --locked -j 2 --test sverif` after the merge of fix row HX-SVERIF-FIX-R2-2: 51 passed, 0 failed, 9 ignored, 3.5 s (debug build). Each ignored test names a finding F2 to F10 and fails when run with `--ignored`.

The fresh-point file now has 801 data rows for 33 public functions (fix row HX-SVERIF-FIX-1-RERUN-CHECKS). `fresh_points_cover_every_function` checks the D2 count of each function and the shell numbers N = 1, 2, 3, 5, 8; `fresh_points_replay` and `fresh_points_replay_f32` check every row in f64 and f32 against the route O oracle (mpmath, `tools/oracle/formulas.py`) within the `tests/common/` bounds; `fresh_points_effectiveness_dispatch_is_bit_equal` checks the dispatcher against the dedicated function, bit for bit, at 70 or more rows. Counts read from the TSV: crossflow unmixed NTU up to 6146 (D2.4 asks up to 1e6); both-mixed NTU down to 1.7e-9 (Bernoulli branch); shell_tube_correction_factor R in {0.37, 0.81, 1 + 5e-10, 1.6, 2.5}; log mean ratio a/b from 1 + 1e-10 to 48.5; correction_factor, size_ua, mean_temperature_difference and ua_from_temperatures cover 6 arrangements (not both-mixed), rate covers 7.

Fix row HX-SVERIF-FIX-R2-2 (2026-12-07): the fresh-point file now has 1076 data rows for 35 public functions. Added: 10 correction_factor and 5 size_ua both-mixed rows (oracle cell `InvalidInput:arrangement`), 60 temperature profile rows (counterflow_temperatures_at and parallel_flow_temperatures_at, variant `z/stream`, oracle route S `mpmath.quad`), and the 200-point approximation grid (variant `grid`). All existing rows are unchanged. No value was outside its bound, so this row opens no new C/D/F finding and adds no ignored test.

## Statements
A grouped SKIPPED result applies to every id in that group; partial checks in its evidence do not establish the full statement.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.12, D1.13, D1.14 | SKIPPED | `cargo public-api` not available. `tools/check_specs.py`: 16 specs, 37 functions, 37 implemented. Exhaustive signatures and types not independently checked. |
| D1.11 | yes | `python3 -I tools/check_specs.py`: 16 specs, 37 functions, 37 implemented, all consistent. |
| D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 | yes | `fresh_points_cover_every_function`, `fresh_points_replay`, `fresh_points_replay_f32` and `fresh_points_effectiveness_dispatch_is_bit_equal` pass with the required counts (20 per function for D2.1, D2.2, D2.6; 10 Cr values for D2.8; 20 points with R near 1 and R > 1 for D2.11; 4 per N in {1, 2, 3} for D2.12; 10 per function for D2.14 and D2.18; 5 per output and arrangement for 7 arrangements for D2.16; 801 rows in f32 for D2.22). D2.10: counterflow_lmtd and parallel_flow_lmtd rows take the temperatures in the order of the statement and match the oracle. |
| D2.3 | SKIPPED | Route O passes for N = 1, 2, 3, 5, 8 (20 forward and 20 inverse rows). Route S (1-2 shell matrix exponential) is not in the generator. |
| D2.4, D2.5, D2.21 | SKIPPED | Route O passes. Route X (`scipy.special.gammainc`, `scipy.optimize.brentq`, numpy float64 forms) is not in the generator, although scipy and numpy load now. D2.4: NTU reaches 6146, not 1e6. |
| D2.7, D2.9 | SKIPPED | Route O passes at the generator precision of `tools/oracle/formulas.py`; a run at 120 digits is not recorded. Branch points are present (NTU < 1/8; a/b within 1e-9 of 1 and at most 2). |
| D2.13 | yes | Fix row HX-SVERIF-FIX-R2-2: `fresh_points_replay` and `fresh_points_replay_f32` check 10 correction_factor points per arrangement for 7 arrangements (route O `cf_ratio`, with the R > 1 swap); the 10 both-mixed points give `InvalidInput` arrangement, as spec/correction_any.yaml says. `fresh_points_shell_tube_correction_dispatch_is_bit_equal`: correction_factor(ShellTube) equals shell_tube_correction_factor bit for bit in f64 and f32 at 30 or more fresh (P, R) (N = 1, 2, 3, 5). `fresh_points_cover_every_function` checks the 7 arrangements. |
| D2.17 | yes | Fix row HX-SVERIF-FIX-R2-2: 5 size_ua points per arrangement for 7 arrangements pass the replay against `UA = ntu(duty/(Cmin dT), Cmin/Cmax) Cmin` (route O); the 5 both-mixed points give `InvalidInput` arrangement, as spec/sizing.yaml says. |
| D2.19 | yes | Fix row HX-SVERIF-FIX-R2-2: the generator adds route S (`profile_s`: `mpmath.quad` of the stream ODE, the counterflow inlet difference found from Tc(1) = Tc,in). 5 cases per function (one with Ch = Cc) at z = 0.1, 0.5, 0.9, both streams: 60 rows. `fresh_points_profiles_cover_cases_and_z` checks the cases and z values; the replay checks every row in f64 and f32 within 16 eps times the largest input or output. |
| D2.20 | yes | Fix row HX-SVERIF-FIX-R2-2: 200-point grid (NTU = 2.5 k, k = 1 to 20; Cr = j/9, j = 0 to 9) against the exact series (route O `cu_eff`). `fresh_points_approximation_grid_within_0_04`: largest absolute error 3.57e-2 (f64 and f32), within 0.04. The "equals the formula of the spec" clause is not checked at the grid points; tests/crossflow_approximation.rs replays the fixture whose route O is the spec formula. |
| D3.1 | no | `d3_1_d3_4_d3_20_every_argument_f64` and `_f32` pass (NaN, +inf, -inf in each float argument of 37 public functions); `f2_series_unit_effectiveness_argument_name` fails: finding F2. |
| D3.2 | yes | `d3_2_d3_3_every_ntu_and_cr_function`, `d3_2_to_d3_4_ranges_and_argument_order`. |
| D3.3 | yes | `d3_2_d3_3_every_ntu_and_cr_function` (cr = -1e-300, 1 + 2^-52, 2 rejected; 0 and 1 accepted). |
| D3.4 | yes | `d3_1_d3_4_d3_20_every_argument_f64` and `_f32` (two bad arguments, the first is named). |
| D3.5 | yes | `d3_5_d3_6_cr_one_branch_and_continuity`, `d3_5_counterflow_cr_one_is_exact_form`. |
| D3.6 | yes | `d3_5_d3_6_cr_one_branch_and_continuity`. |
| D3.7 | no | `d3_7_d3_8_inverse_limits_every_arrangement` passes at the limits of the closed forms; the Cmin-mixed limit 1 of the statement is not met (finding F7) and crossflow unmixed exceeds 1 at large NTU (finding F3). |
| D3.8 | yes | `d3_7_d3_8_inverse_limits_every_arrangement`, `d3_7_d3_8_inverse_limits`. |
| D3.9 | yes | `d3_9_crossflow_unmixed_range_end` (1e6 accepted, next float rejected, time below 1 s). |
| D3.10 | yes | `d3_10_d3_11_shell_passes_and_one_shell_form`, `d3_10_shell_passes` (0 rejected, u32::MAX finite or NoValue). |
| D3.11 | yes | `d3_10_d3_11_shell_passes_and_one_shell_form`. |
| D3.12 | yes | `d3_12_d3_13_lmtd_branch_and_cross`, `d3_12_lmtd_edges`. |
| D3.13 | yes | `d3_12_d3_13_lmtd_branch_and_cross`. |
| D3.14 | yes | `d3_14_both_mixed_bernoulli_switch`. |
| D3.15 | no | `d3_15_correction_factor_edges` passes for P = 0, P R >= 1, R = 0 and the R = 1 branch; `f4_correction_factor_at_max_p` fails: finding F4. |
| D3.16 | yes | `d3_16_both_mixed_in_dispatchers`. |
| D3.17 | yes | `d3_17_d3_18_d3_19_rate_and_size_every_arrangement` (7 arrangements). |
| D3.18 | no | Six arrangements pass in `d3_17_d3_18_d3_19_rate_and_size_every_arrangement`; `f5_rate_crossflow_unmixed_huge_ua` fails: finding F5. |
| D3.19 | yes | `d3_17_d3_18_d3_19_rate_and_size_every_arrangement` (6 arrangements; both mixed has no size_ua, D3.16). |
| D3.20 | yes | `d3_1_d3_4_d3_20_every_argument_f64` and `_f32` (smallest subnormal and smallest normal in each argument). |
| D3.21 | no | `d3_21_largest_finite_inputs` passes except crossflow unmixed `rate` with ua = MAX: finding F5. |
| D3.22 | yes | `d3_22_f32_overflow_is_no_value`. |
| D3.23 | yes | `d3_23_f32_small_ntu_and_cr_near_one`. |
| D3.24 | SKIPPED | `d3_24_d3_25_error_variants` reaches InvalidInput and NoValue from public calls. NoConvergence is only constructed; no public call that reaches it was found, and unreachability is not proven. |
| D3.25 | yes | `d3_24_d3_25_error_variants`, `d3_25_error_display_names_variant` (Display text, `core::error::Error`). |
| D3.26 | yes | `d3_26_d3_27_d3_28_more_edges`, `d3_26_both_mixed_inverse_edges`. |
| D3.27 | no | Cr = 1e-6 is checked in `d3_26_d3_27_d3_28_more_edges`; `f6_subnormal_cr_equals_cr_zero` fails: finding F6. |
| D3.28 | yes | `d3_26_d3_27_d3_28_more_edges` (z = 0, z = 1 against `rate`, z out of range and NaN). |
| D4.1 | no | `d4_1_effectiveness_in_unit_interval` (10000 points per function, f64 and f32) passes except crossflow unmixed above 1: finding F3. |
| D4.2 | no | `d4_2_to_d4_8_effectiveness_grid` (200 NTU per Cr, 11 Cr) passes; crossflow unmixed is excluded above NTU 50, where it falls: finding F3. |
| D4.3 | no | `d4_2_to_d4_8_effectiveness_grid` passes with crossflow unmixed above NTU 50 excluded; there it rises with Cr: finding F8. |
| D4.4 | yes | `d4_2_to_d4_8_effectiveness_grid` (20 NTU, 7 arrangements, within 2 eps). |
| D4.5 | yes | `d4_2_to_d4_8_effectiveness_grid` (parallel flow <= counterflow on the grid). |
| D4.6 | no | `d4_2_to_d4_8_effectiveness_grid` prints `D4.6 shell 1 < crossflow unmixed at 2000 grid points`; `f10_shell_one_above_crossflow_unmixed` fails: finding F10. The other orderings hold. |
| D4.7 | no | `d4_2_to_d4_8_effectiveness_grid` passes against the closed-form limits; the Cmin-mixed limit 1 of the statement fails: finding F7. |
| D4.8 | yes | `d4_2_to_d4_8_effectiveness_grid` (NTU 1e-8, 1e-12; approximation within 1e-3). |
| D4.9 | yes | `d4_9_round_trip_every_inverse` (100 points per inverse, condition bound), `d4_9_round_trip_counterflow`. |
| D4.10 | yes | `d4_10_to_d4_14_correction_and_shells`. |
| D4.11 | yes | `d4_10_to_d4_14_correction_and_shells`. |
| D4.12 | yes | `d4_10_to_d4_14_correction_and_shells` (50 points, N = 1, 2). |
| D4.13 | yes | `d4_10_to_d4_14_correction_and_shells` (N = 1 to 64). |
| D4.14 | yes | `d4_10_to_d4_14_correction_and_shells`. |
| D4.15 | yes | `d4_15_equal_capacity_mixed_agree`. |
| D4.16 | yes | `d4_16_energy_balance_f64_f32` (1000 cases, 7 arrangements, f64 and f32). The 4 eps bound is relative to duty + max(c) max(abs(T)), because an outlet temperature is rounded relative to its own size. |
| D4.17 | no | `d4_17_d4_18_second_law_and_large_ua` passes within 4 eps of the temperatures; in the strict form parallel flow has t_cold_out > t_hot_out at 1 of 1000 cases: finding F9. |
| D4.18 | yes | `d4_17_d4_18_second_law_and_large_ua` (ua = 1e6 Cmin, Cr = 0.5: counterflow, parallel flow, Cmax mixed; ua = 0). |
| D4.19 | yes | `d4_19_lmtd_properties` (1000 points). |
| D4.20 | no | `d4_20_d4_21_d4_22_lmtd_identities` passes with the condition bound of the LMTD; at the stated relative 1e-12, 20 of 400 cases fail: finding F9. |
| D4.21 | yes | `d4_20_d4_21_d4_22_lmtd_identities` (20 cases, 6 arrangements, relative 1e-8). |
| D4.22 | yes | `d4_20_d4_21_d4_22_lmtd_identities` (20 cases). |
| D4.23 | yes | `d4_23_d4_24_profile_and_crossflow_bounds` (101 z, 4 cases). |
| D4.24 | yes | `d4_23_d4_24_profile_and_crossflow_bounds` (NTU to 16, 11 Cr). |
| D4.25 | no | `d4_25_d4_26_scale_and_swap` passes for 6 arrangements (100 cases); crossflow unmixed misses 4 eps: finding F8. |
| D4.26 | yes | `d4_25_d4_26_scale_and_swap` (20 cases; counterflow, parallel flow, crossflow unmixed, both mixed; temperatures mirrored). |
| D4.27 | no | `d4_27_f32_agrees_with_f64` passes for the other forward functions and every inverse (condition bound); crossflow unmixed and its approximation miss 4 f32 eps: finding F8. |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D5.19, D5.20 | SKIPPED | The gate runs the binding tests (C, wasm, Go, Python and others). The per-function and error-variant inventory per binding is not done; no absent or open binding is graded as missing. |
| D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9, D6.10 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py`: rustdoc sections OK. Units, range, citation and f32-policy review not done. PLAN.md says no both-mixed inverse, while spec/both_mixed_inverse.yaml exists (documentation discrepancy, not a code failure). |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: files match tests/fixtures/MANIFEST. |
| D7.2, D7.3, D7.4, D7.5, D7.6, D7.7, D7.8, D7.9 | SKIPPED | Mutation and scratch-body checks and the semantic test audit are not done in this row. |
| D7.10 | yes | `tools/gate.sh` exits 0, last line `GATE GREEN` (see Gate result). |

Gate result: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (Rust, C, Go, wasm, Excel XLL and the other steps). This run used the default TMPDIR and XDG_CACHE_HOME, because the environment-prefixed form of the command was not permitted in this session. The Wine failure of the first check did not occur again.

## Findings
F1, grade B, still open: the audit is not complete. Closed part: D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 and D7.10 are now yes (evidence in the table). Closed by fix row HX-SVERIF-FIX-R2-2: D2.13, D2.17, D2.19 and D2.20. Open part: route S and route X (D2.3, D2.4, D2.5, D2.21), 120-digit runs, the binding inventory (D5), the documentation review (D6) and the mutation checks (D7). In the open part, no check showed a wrong value; this is an audit limitation, not a code fault, so there is no ignored failing test. The follow-up rows are in docs/sverif/followups.md. The D3 and D4 part of F1 is now closed by the clause audit (one row per statement above); it opened findings F2 to F10.

Each finding below has an ignored test in tests/sverif.rs. The recorded output is from `cargo test --offline --test sverif -- --ignored`.

- F2, grade C (D3.1): `f2_series_unit_effectiveness_argument_name`. The argument of `series_counterflow_effectiveness` and `series_parallel_effectiveness` is `unit_effectiveness`, but the error names `effectiveness`. Output: `left: Some("effectiveness")`, `right: Some("unit_effectiveness")`.
- F3, grade D (D4.1, D4.2, D3.7): `f3_crossflow_unmixed_effectiveness_at_most_one`. Crossflow unmixed effectiveness is above 1 and falls with NTU at large NTU. Output: `ntu 100 cr 0.1: 1.000000000000001e0`, `falls at ntu 1000 cr 0.1: 9.99999999999998e-1`.
- F4, grade C (D3.15): `f4_correction_factor_at_max_p`. At P = `shell_tube_max_p` with 2 or 3 shells, F is finite and not NoValue. Output: `N 2 R 1.6 P 0.549632060545274: Ok(0.05841879119553327)`.
- F5, grade C (D3.18, D3.21): `f5_rate_crossflow_unmixed_huge_ua`. Output: `Err(InvalidInput { name: "ntu", reason: "must be at most 1e6" })`.
- F6, grade C (D3.27): `f6_subnormal_cr_equals_cr_zero`. Output: `crossflow_unmixed ntu 0.001 cr 5e-324: Err(NoValue { reason: "the result is not a finite value of the type" })`.
- F7, grade C, statement text (D3.7, D4.7): `f7_cmin_mixed_limit_is_one_as_stated`. The closed form tends to 1 - exp(-1/Cr). Output at NTU 1e6, Cr 0.5: `0.8646647167633873`.
- F8, grade C (D4.3, D4.25, D4.27): `f8_crossflow_unmixed_four_eps`. Crossflow unmixed (exact and approximation) misses the 4 eps bounds. Output: `F8: 64 failed rows` (13 D4.27 rows, for example `crossflow_unmixed 1.6595031 0.7056813: 0.6401679235086497 0.6401683688163757`; 2 D4.25 rows; 49 D4.3 rows from NTU 66.9 up).
- F9, grade C, statement text (D4.17, D4.20): `f9_lmtd_identity_and_second_law_strict`. Near equilibrium, the LMTD of rounded outlet temperatures is ill-conditioned and the parallel-flow outlets can cross by rounding. Output: `F9: 21 failed rows` (4 counterflow and 16 parallel-flow D4.20 rows, for example `ParallelFlow ...: 5.863901861910339 5.8639109931802205`; 1 strict D4.17 row).
- F10, grade C, statement text (D4.6): `f10_shell_one_above_crossflow_unmixed`. Output: `F10: 12 failed rows`, for example `ntu 1 cr 0.25: shell 0.5841079256577804 crossflow 0.5880113263793367`.

F3 is grade D. This row does not change the grade line below; the next recheck row grades the report.

SVERIF: B 2026-12-07 d252f2d6d9298e61818b71dded6cf70988cc5173
