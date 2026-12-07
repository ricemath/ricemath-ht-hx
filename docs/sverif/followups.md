KEY_TAIL: SVERIF-FIX-R3-1-CROSSFLOW-UNMIXED-RANGE
TITLE: Hx SVERIF fix R3 1: keep crossflow unmixed effectiveness in range and accurate
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F3 (grade D), F5 and F8 of docs/sverif/report.md, statements D3.7, D3.18, D3.21, D4.1, D4.2, D4.3, D4.25 and D4.27. Crossflow unmixed effectiveness exceeds 1 and falls with NTU at large NTU, rises with Cr above NTU 66.9, misses the 4 eps bounds of D4.25 and D4.27 in f64 and f32, and `rate` with crossflow unmixed and ua = f64::MAX gives InvalidInput "ntu" instead of a value. Clamp or reformulate the series in the large-NTU region, compute the f32 path to the bound of D4.27, and let `rate` saturate the NTU as D3.18 says. Turn on the ignored tests `f3_crossflow_unmixed_effectiveness_at_most_one`, `f5_rate_crossflow_unmixed_huge_ua` and `f8_crossflow_unmixed_four_eps`.
Files it may change: src/crossflow_unmixed.rs, src/rating.rs, tests/sverif.rs, tests/crossflow_unmixed.rs, docs/sverif/report.md.
Pass when: `cargo test --offline --test sverif -- --include-ignored f3_ f5_ f8_` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given crossflow_unmixed_effectiveness at NTU from 1e2 to 1e6 and Cr in {0.1, 0.25, 0.5, 0.75}, when it is called, then each value is at most 1 and does not fall as NTU rises (`f3_crossflow_unmixed_effectiveness_at_most_one` passes without `#[ignore]`).
2. Given `rate` with crossflow unmixed and ua = f64::MAX, when it is called, then it returns Ok with the outlet temperatures of the NTU limit (`f5_rate_crossflow_unmixed_huge_ua` passes without `#[ignore]`).
3. Given the D4.3, D4.25 and D4.27 rows of `f8_crossflow_unmixed_four_eps`, when the test runs, then 0 rows fail and the test has no `#[ignore]`.
4. Given tests/sverif/generated/fresh_points.tsv, when `fresh_points_replay` and `fresh_points_replay_f32` run, then every crossflow unmixed row still passes.

KEY_TAIL: SVERIF-FIX-R3-2-SERIES-AND-CORRECTION
TITLE: Hx SVERIF fix R3 2: series argument name and correction factor at the largest P
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F2 and F4 of docs/sverif/report.md, statements D3.1 and D3.15. series_counterflow_effectiveness and series_parallel_effectiveness name the argument `effectiveness` in InvalidInput, but the argument is `unit_effectiveness`. shell_tube_correction_factor with 2 or 3 shells gives a finite F at P = shell_tube_max_p (for example N 2, R 1.6, P 0.549632060545274 gives Ok(0.05841879119553327)) instead of NoValue. Turn on the ignored tests `f2_series_unit_effectiveness_argument_name` and `f4_correction_factor_at_max_p`.
Files it may change: src/shell_tube.rs, src/error.rs, src/correction.rs, tests/sverif.rs, tests/correction_any.rs, docs/sverif/report.md.
Pass when: `cargo test --offline --test sverif -- --include-ignored f2_ f4_` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given a NaN unit_effectiveness, when series_counterflow_effectiveness or series_parallel_effectiveness is called, then the InvalidInput error names `unit_effectiveness` (`f2_series_unit_effectiveness_argument_name` passes without `#[ignore]`).
2. Given P = shell_tube_max_p(R, N) for N in {2, 3} and R in {0.5, 1.6}, when shell_tube_correction_factor is called, then it returns NoValue (`f4_correction_factor_at_max_p` passes without `#[ignore]`).
3. Given P below shell_tube_max_p, when `d3_15_correction_factor_edges` and `d4_10_to_d4_14_correction_and_shells` run, then they still pass.

KEY_TAIL: SVERIF-FIX-R3-3-SUBNORMAL-CR
TITLE: Hx SVERIF fix R3 3: a subnormal Cr gives the Cr = 0 value in crossflow
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F6 of docs/sverif/report.md, statement D3.27. With Cr = 5e-324 crossflow unmixed gives NoValue at small NTU and 1.0 at NTU 2, and the Cmax-mixed and Cmin-mixed forms give 0.0 or 1.0, where Cr = 0 gives 1 - exp(-NTU). Treat a Cr below the threshold of the statement with the Cr = 0 form or a series that is exact there. Turn on the ignored test `f6_subnormal_cr_equals_cr_zero`.
Files it may change: src/crossflow_unmixed.rs, src/crossflow_mixed.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `cargo test --offline --test sverif -- --include-ignored f6_` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given Cr = 5e-324 or 2.2250738585072014e-308 and NTU in {0.001, 0.5, 2, 30}, when the crossflow unmixed, Cmax-mixed and Cmin-mixed effectiveness functions are called, then each value is within 4 eps of the Cr = 0 value (`f6_subnormal_cr_equals_cr_zero` passes without `#[ignore]`).
2. Given Cr = 1e-6, when `d3_26_d3_27_d3_28_more_edges` runs, then it still passes.
3. Given the fresh points, when `fresh_points_replay` runs, then every crossflow row still passes.

KEY_TAIL: SVERIF-FIX-R3-4-STATEMENT-TEXT
TITLE: Hx SVERIF fix R3 4: decide the D4 statement text of F7, F9 and F10
SIZE: m
DEPENDS_ON: none
TEXT:
Findings F7, F9 and F10 of docs/sverif/report.md, statements D3.7, D4.6, D4.7, D4.17 and D4.20. The code matches the textbook forms; the statements of docs/sverif/dod.md ask for more: a Cmin-mixed limit of 1 (the form tends to 1 - exp(-1/Cr)), a 1e-12 LMTD identity and a strict second law near equilibrium where the outlets are rounded, and shell-tube N = 1 at or above crossflow unmixed (it is below at 12 grid points). The owner decides the corrected statement text; the row then changes the three ignored tests to check the corrected statements and turns them on. Turn on the ignored tests `f7_cmin_mixed_limit_is_one_as_stated`, `f9_lmtd_identity_and_second_law_strict` and `f10_shell_one_above_crossflow_unmixed`.
Files it may change: docs/sverif/dod.md, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `cargo test --offline --test sverif -- --include-ignored f7_ f9_ f10_` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D3.7, D4.6, D4.7, D4.17 and D4.20 are read, then each states the limit, ordering or bound that the textbook form satisfies, with its source.
2. Given NTU 1e6 and Cr 0.5, when `f7_cmin_mixed_limit_is_one_as_stated` checks the corrected D4.7 limit, then it passes without `#[ignore]`.
3. Given the 400 LMTD cases and 1000 second-law cases, when `f9_lmtd_identity_and_second_law_strict` checks the corrected bound, then 0 rows fail and the test has no `#[ignore]`.
4. Given the D4.6 grid, when `f10_shell_one_above_crossflow_unmixed` checks the corrected ordering, then 0 rows fail and the test has no `#[ignore]`.

KEY_TAIL: SVERIF-FIX-R3-5-DOCUMENTATION-GAPS
TITLE: Hx SVERIF fix R3 5: close the documentation gaps of D1.9 and D6
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F11 of docs/sverif/report.md, statements D1.9, D6.1, D6.2, D6.4 and D6.7. Say in README.md that plate correlations are absent and that a plate exchanger in counterflow or parallel flow uses the counterflow and parallel-flow functions; state the f32 rule in each public function doc; give each function doc its citation with the `read` value; correct the src/lib.rs sentence that every public function is re-exported at the root (or re-export the 15 functions); correct PLAN.md lines 34 and 35 about the both-mixed inverse. There is no ignored test to turn on; change no function body.
Files it may change: README.md, PLAN.md, src/lib.rs, src/shell_tube.rs, src/flow.rs, src/flow_inverse.rs, src/crossflow_unmixed.rs, src/crossflow_mixed.rs, src/crossflow_inverse.rs, src/correction.rs, src/lmtd.rs, src/rating.rs, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given README.md, when it is searched for "plate", then it says that plate correlations are absent and which functions a plate exchanger uses.
2. Given each `pub fn` doc of src/, when a test in tests/sverif.rs reads it, then it names its f32 rule and a citation with a `read` value.
3. Given src/lib.rs and PLAN.md, when they are read, then the root re-export sentence and the both-mixed inverse sentence match the code.
4. Given docs/sverif/report.md, when it is read, then D1.9, D6.1, D6.2, D6.4 and D6.7 are yes with evidence.

KEY_TAIL: SVERIF-FIX-R3-6-BINDINGS-AND-SKIPPED
TITLE: Hx SVERIF fix R3 6: wasm and Go cgo coverage and the SKIPPED D5 checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D5.3, D5.4, D5.5, D5.7, D5.8, D5.9, D5.12, D5.13 to D5.19 and D3.24. The wasm tests do not replay 11 functions and 2 error variants (D5.8); Go cgo exposes 22 of 37 functions (D5.13); the per-code C call, the error-detail check, the wasm `function_count` call, the tolerance reread and the 50-call and 100-point cross tables are not done. Add the missing wasm replays and Go cgo wrappers and tests, and record each D5 statement with its command and output. There is no ignored test to turn on; change no src/ line.
Files it may change: wasm/tests/replay.mjs, go/cgo/hthxcgo.go, go/cgo/hthxcgo_test.go, capi/tests/smoke.c, tests/sverif.rs, docs/sverif/report.md.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the wasm tests, when `d5_binding_inventory_matches_report` runs, then the wasm line has no untested function and no untested error variant.
2. Given go/cgo/hthxcgo.go, when the inventory runs, then Go cgo exposes 37/37 spec functions and its tests name every exposed error variant.
3. Given capi/tests/smoke.c, when the gate runs it, then each arrangement code 0 to 6 gives the Rust value of its `Arrangement` variant.
4. Given docs/sverif/report.md, when it is read, then each D5 statement is yes or no with evidence, or SKIPPED with the missing tool named.
