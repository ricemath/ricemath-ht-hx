# SVERIF report: check of the code against docs/sverif/dod.md

Recheck 1 (row HX-SVERIF-4-RECHECK-1), after the fix row HX-SVERIF-FIX-1-RERUN-CHECKS.
Base commit: d252f2d6d9298e61818b71dded6cf70988cc5173. Date: 2026-12-07.
The first check (base 11b3c5e63760bf7c5b6e7787765ff9f7d853b774, 2026-12-06) graded B with one open finding, F1.

## Tools and validation
`python3 -I -c 'import mpmath'` succeeds on this recheck: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 load with the default Python 3 and `-I`. `python3 -I tools/sverif/fresh_points.py --out <temporary file>` followed by `cmp` with `tests/sverif/generated/fresh_points.tsv` reproduces the committed TSV byte for byte (header `mpmath 1.3.0 upstream none`). `cargo public-api` and llvm-tools-preview are still not available here; coverage is SKIPPED and is never correctness evidence. The upstream `ht` source and the printed source text (Shah and Sekulic) are still not available; no upstream result is claimed.

`cargo test --offline --locked -j 2 --test sverif`: 22 passed, 0 failed, 0 ignored, 0.45 s. After fix row HX-SVERIF-FIX-R2-2: 25 passed, 0 failed, 0 ignored, 0.56 s. No test in tests/sverif.rs has `#[ignore]`: the first check opened no C/D/F finding, so there was no ignored regression to turn on.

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
| D2.20 | yes | Fix row HX-SVERIF-FIX-R2-2: 200-point grid (NTU = 2.5 k, k = 1 to 20; Cr = j/9, j = 0 to 9) against the exact series (route O `cu_eff`). `fresh_points_approximation_grid_within_0_04`: largest absolute error 3.57e-2 (f64 and f32), within 0.04. The "equals the formula of the spec" clause is checked only through the 0.04 bound. |
| D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D3.24, D3.25, D3.26, D3.27, D3.28 | SKIPPED | Retained `d3_*` tests pass; they sample arguments and types and do not establish every clause. Not rechecked in this row (time). |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22, D4.23, D4.24, D4.25, D4.26, D4.27 | SKIPPED | `d4_properties_grid`, `d4_9_round_trip_counterflow`, `d4_15_equal_capacity_mixed_agree` pass; larger grids and other properties remain unchecked. |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D5.19, D5.20 | SKIPPED | The gate runs the binding tests (C, wasm, Go, Python and others). The per-function and error-variant inventory per binding is not done; no absent or open binding is graded as missing. |
| D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9, D6.10 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py`: rustdoc sections OK. Units, range, citation and f32-policy review not done. PLAN.md says no both-mixed inverse, while spec/both_mixed_inverse.yaml exists (documentation discrepancy, not a code failure). |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: files match tests/fixtures/MANIFEST. |
| D7.2, D7.3, D7.4, D7.5, D7.6, D7.7, D7.8, D7.9 | SKIPPED | Mutation and scratch-body checks and the semantic test audit are not done in this row. |
| D7.10 | yes | `tools/gate.sh` exits 0, last line `GATE GREEN` (see Gate result). |

Gate result: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (Rust, C, Go, wasm, Excel XLL and the other steps). This run used the default TMPDIR and XDG_CACHE_HOME, because the environment-prefixed form of the command was not permitted in this session. The Wine failure of the first check did not occur again.

## Findings
F1, grade B, still open: the audit is not complete. Closed part: D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 and D7.10 are now yes (evidence in the table). Closed by fix row HX-SVERIF-FIX-R2-2: D2.13, D2.17, D2.19 and D2.20. Open part: route S and route X (D2.3, D2.4, D2.5, D2.21), 120-digit runs, the D3 and D4 clause audit, the binding inventory (D5), the documentation review (D6) and the mutation checks (D7). No check showed a wrong value; this is an audit limitation, not a code fault, so there is no ignored failing test. The follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-07 d252f2d6d9298e61818b71dded6cf70988cc5173
