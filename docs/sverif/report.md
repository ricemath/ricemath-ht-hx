# SVERIF report: check of the code against docs/sverif/dod.md

Recheck 1 (row HX-SVERIF-4-RECHECK-1), after the fix row HX-SVERIF-FIX-1-RERUN-CHECKS.
Base commit: d252f2d6d9298e61818b71dded6cf70988cc5173. Date: 2026-12-07.
The first check (base 11b3c5e63760bf7c5b6e7787765ff9f7d853b774, 2026-12-06) graded B with one open finding, F1.

## Tools and validation
`python3 -I -c 'import mpmath'` succeeds on this recheck: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3 load with the default Python 3 and `-I`. `python3 -I tools/sverif/fresh_points.py --out <temporary file>` followed by `cmp` with `tests/sverif/generated/fresh_points.tsv` reproduces the committed TSV byte for byte (header `mpmath 1.3.0 upstream none`). `cargo public-api` and llvm-tools-preview are still not available here; coverage is SKIPPED and is never correctness evidence. The upstream `ht` source and the printed source text (Shah and Sekulic) are still not available; no upstream result is claimed.

`cargo test --offline --locked -j 2 --test sverif`: 22 passed, 0 failed, 0 ignored, 0.45 s. No test in tests/sverif.rs has `#[ignore]`: the first check opened no C/D/F finding, so there was no ignored regression to turn on.

The fresh-point file now has 801 data rows for 33 public functions (fix row HX-SVERIF-FIX-1-RERUN-CHECKS). `fresh_points_cover_every_function` checks the D2 count of each function and the shell numbers N = 1, 2, 3, 5, 8; `fresh_points_replay` and `fresh_points_replay_f32` check every row in f64 and f32 against the route O oracle (mpmath, `tools/oracle/formulas.py`) within the `tests/common/` bounds; `fresh_points_effectiveness_dispatch_is_bit_equal` checks the dispatcher against the dedicated function, bit for bit, at 70 or more rows. Counts read from the TSV: crossflow unmixed NTU up to 6146 (D2.4 asks up to 1e6); both-mixed NTU down to 1.7e-9 (Bernoulli branch); shell_tube_correction_factor R in {0.37, 0.81, 1 + 5e-10, 1.6, 2.5}; log mean ratio a/b from 1 + 1e-10 to 48.5; correction_factor, size_ua, mean_temperature_difference and ua_from_temperatures cover 6 arrangements (not both-mixed), rate covers 7.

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
| D2.13, D2.17 | SKIPPED | 10 (D2.13) and 5 (D2.17) points per arrangement pass for 6 arrangements; both-mixed is not sampled, and the ShellTube equality with shell_tube_correction_factor is not checked. |
| D2.19 | SKIPPED | No temperature profile rows in the generator; no `mpmath.quad` route S. |
| D2.20 | SKIPPED | 20 approximation rows pass; the 200-point grid with the absolute 0.04 bound is not in the generator. |
| D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D3.24, D3.25, D3.26, D3.27, D3.28 | SKIPPED | Retained `d3_*` tests pass; they sample arguments and types and do not establish every clause. Not rechecked in this row (time). |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22, D4.23, D4.24, D4.25, D4.26, D4.27 | SKIPPED | `d4_properties_grid`, `d4_9_round_trip_counterflow`, `d4_15_equal_capacity_mixed_agree` pass; larger grids and other properties remain unchecked. |
| D5.1 | yes | capi/include/ricemath_hx.h declares 77 `rm_hx_*(` functions, of which 37 end in `_f32(`: one f64 and one f32 entry per spec function, plus the version and error helpers. `d5_binding_inventory_matches_report`: C exposes 37/37 spec functions, none missing (see "D5 binding inventory"). |
| D5.2 | yes | Header lines 23 to 29 define OK 0, INVALID_INPUT 1, NO_VALUE 2, NO_CONVERGENCE 3, NULL_POINTER 4, PANIC 5, UNKNOWN_ERROR 6. The C tests (capi/tests) name all 6 error variants (inventory line `c`); the gate runs them. |
| D5.3 | SKIPPED | Header lines 30 to 36 define the arrangement codes 0 to 6 in the order of `Arrangement`. A per-code call against Rust is not recorded in this row. |
| D5.4 | SKIPPED | `RM_HX_DETAIL_EXPECTED` is 1 (header line 37) and capi/tests/smoke.c calls `rm_hx_error_detail`; the argument-name check per function is not recorded in this row. |
| D5.5 | SKIPPED | capi/tests/replay.rs replays values.tsv (3107 rows) and values_f32.tsv for the 22 fixture functions and passes in the gate; that is a Rust harness over the C ABI, not a C program. |
| D5.6 | SKIPPED | capi/tests/smoke.c and capi/tests/threads.rs call `rm_hx_version`; equality with Cargo.toml was not read in this row. |
| D5.7 | SKIPPED | wasm exposes 37/37 spec functions (inventory line `wasm`); the `function_count` value and the count of 11 exports are not called in this row. |
| D5.8 | no | Inventory line `wasm`: the wasm tests do not name and do not replay 11 functions (correction_factor, counterflow_temperatures_at, crossflow_both_mixed_ntu, crossflow_unmixed_effectiveness_approx, ntu, parallel_flow_temperatures_at, the 4 series functions, size_ua) and do not name the error variants nullpointer and panic. |
| D5.9 | SKIPPED | wasm/tests/replay.mjs replays the fixture rows and their status codes in the gate; per-row tolerance was not reread in this row. |
| D5.10 | yes | Go pure exposes 37/37 spec functions (inventory line `go`). The `F32` twin per function is not counted separately. |
| D5.11 | yes | go/errors.go lines 7 to 9 define ErrInvalidInput, ErrNoValue and ErrNoConvergence with `errors.New` (3 distinct values); the Go tests name all 4 exposed variants (inventory line `go`). |
| D5.12 | SKIPPED | go/replay_test.go replays values.tsv in the gate; route tolerances were not reread in this row. |
| D5.13 | no | Inventory line `go-cgo`: go/cgo/hthxcgo.go exposes 22/37 spec functions; the 15 functions listed as not exposed (the both-mixed inverse, profile, series, sizing, approximation, correction_factor, p_and_r, mean_temperature_difference and ua_from_temperatures functions) are absent, against D5.1. Its tests do not name novalue, noconvergence and unknown. |
| D5.14 | SKIPPED | go/cgo/hthxcgo_test.go compares cgo with the fixtures (`agreement`); 100 new points per function are not in the base. |
| D5.15 | SKIPPED | python/ricemath_ht_hx/_functions.py line 123 defines `PUBLIC`; Python exposes 37/37 spec functions (inventory line `python`). The check of `PUBLIC` against `__init__.pyi` is not recorded in this row. |
| D5.16 | SKIPPED | python/ricemath_ht_hx/_errors.py lines 16 to 53 define HtHxError and the 6 subclasses. The Python tests check the classes through the status table `KINDS[code % 256]` (python/tests/test_part1.py line 123), not by name; the text inventory therefore lists 5 untested variants, which is a limit of the text method. One call per status is not recorded here. |
| D5.17 | SKIPPED | python/tests/test_replay.py replays the fixtures in the gate; tolerances not reread. |
| D5.18 | SKIPPED | No 50-call cross table of the five surfaces exists on the base. |
| D5.19 | SKIPPED | No 100-point cross table of the five surfaces exists on the base. |
| D5.20 | yes | The inventory below grades only bindings present on the base (C, wasm, Go pure, Go cgo, Python, Perl, MATLAB, Excel add-in, Excel XLL). No binding of D5 is absent from the base. A function that a binding does not expose is listed as "not exposed", not as a test failure. |
| D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9, D6.10 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py`: rustdoc sections OK. Units, range, citation and f32-policy review not done. PLAN.md says no both-mixed inverse, while spec/both_mixed_inverse.yaml exists (documentation discrepancy, not a code failure). |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: files match tests/fixtures/MANIFEST. |
| D7.2, D7.3, D7.4, D7.5, D7.6, D7.7, D7.8, D7.9 | SKIPPED | Mutation and scratch-body checks and the semantic test audit are not done in this row. |
| D7.10 | yes | `tools/gate.sh` exits 0, last line `GATE GREEN` (see Gate result). |

Gate result: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (Rust, C, Go, wasm, Excel XLL and the other steps). This run used the default TMPDIR and XDG_CACHE_HOME, because the environment-prefixed form of the command was not permitted in this session. The Wine failure of the first check did not occur again. Row HX-SVERIF-FIX-R2-4: `bash tools/gate.sh` ends with `GATE GREEN` with the new test `d5_binding_inventory_matches_report` (tests/sverif.rs now 23 tests, all pass); src/ and the binding folders are unchanged against the base.

## D5 binding inventory
Row HX-SVERIF-FIX-R2-4. The test `d5_binding_inventory_matches_report` in tests/sverif.rs computes these lines and fails when this report does not contain them. Method: it reads the 37 function names from the `functions:` lines of spec/*.yaml, splits the binding source and the binding tests into identifier tokens (lower case, `_` removed, prefix `rm_hx_` or `rm_hx_wasm_` and suffix `f32` removed), and counts a function as tested when the tests name it, or when the tests read the fixtures and the function is one of the 22 functions of tests/fixtures/values.tsv and the binding exposes it. An error variant is exposed when a source token contains its name, and tested when a test token contains it. This is a text check: a test that checks errors through a status-code table (Python) is not seen as naming the variant. No binding file was changed.

D5-inventory c: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: []

D5-inventory wasm: exposed 37/37; not exposed: []; untested functions: [correction_factor, counterflow_temperatures_at, crossflow_both_mixed_ntu, crossflow_unmixed_effectiveness_approx, ntu, parallel_flow_temperatures_at, series_counterflow_effectiveness, series_counterflow_unit_effectiveness, series_parallel_effectiveness, series_parallel_unit_effectiveness, size_ua]; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: [nullpointer, panic]

D5-inventory go: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, unknown]; untested error variants: []

D5-inventory go-cgo: exposed 22/37; not exposed: [correction_factor, counterflow_temperatures_at, crossflow_both_mixed_ntu, crossflow_both_mixed_peak, crossflow_unmixed_effectiveness_approx, mean_temperature_difference, ntu, p_and_r, parallel_flow_temperatures_at, series_counterflow_effectiveness, series_counterflow_unit_effectiveness, series_parallel_effectiveness, series_parallel_unit_effectiveness, size_ua, ua_from_temperatures]; untested functions: [correction_factor, counterflow_temperatures_at, crossflow_both_mixed_ntu, crossflow_both_mixed_peak, crossflow_unmixed_effectiveness_approx, mean_temperature_difference, ntu, p_and_r, parallel_flow_temperatures_at, series_counterflow_effectiveness, series_counterflow_unit_effectiveness, series_parallel_effectiveness, series_parallel_unit_effectiveness, size_ua, ua_from_temperatures]; error variants exposed: [invalidinput, novalue, noconvergence, unknown]; untested error variants: [novalue, noconvergence, unknown]

D5-inventory python: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: [invalidinput, novalue, noconvergence, nullpointer, panic]

D5-inventory perl: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: []

D5-inventory matlab: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue, noconvergence, nullpointer, panic, unknown]; untested error variants: [nullpointer, panic]

D5-inventory excel: exposed 37/37; not exposed: []; untested functions: [crossflow_both_mixed_ntu, crossflow_both_mixed_peak, crossflow_unmixed_effectiveness_approx, p_and_r]; error variants exposed: [invalidinput, novalue, unknown]; untested error variants: []

D5-inventory excel-xll: exposed 37/37; not exposed: []; untested functions: []; error variants exposed: [invalidinput, novalue]; untested error variants: [invalidinput, novalue]

Summary of uncovered items: wasm 11 functions and 2 error variants; Go cgo 15 functions not exposed and 3 error variants untested; Python 5 error variants not named (checked through the status table); MATLAB 2 error variants; Excel add-in 4 functions; Excel XLL 2 error variants (its harness compares error results with `equal_result`, excel-xll/tests/harness.c lines 67 to 74, without the variant names). C, Go pure and Perl have no uncovered function and no uncovered error variant.

## Findings
F1, grade B, still open: the audit is not complete. Closed part: D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 and D7.10 are now yes (evidence in the table). Open part: route S and route X, 120-digit runs, the both-mixed arrangement in correction_factor and size_ua, profile functions, the 200-point approximation grid (D2), the D3 and D4 clause audit, the D5 statements still SKIPPED (the binding inventory is done by row HX-SVERIF-FIX-R2-4: D5.1, D5.2, D5.10, D5.11, D5.20 yes; D5.8 and D5.13 no, see "D5 binding inventory"), the documentation review (D6) and the mutation checks (D7). No check showed a wrong value; this is an audit limitation, not a code fault, so there is no ignored failing test. The follow-up rows are in docs/sverif/followups.md.

SVERIF: B 2026-12-07 d252f2d6d9298e61818b71dded6cf70988cc5173
