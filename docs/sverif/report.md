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
| D1.1 | yes | Row HX-SVERIF-FIX-R2-5. `cargo public-api` is not available, so `d1_1_scope_functions_are_root_reexports` (tests/sverif.rs) reads src/lib.rs: the 22 scope functions are `pub fn` and in a root `pub use`. |
| D1.2, D1.3 | yes | `d1_types_dependencies_and_version`: `pub use` of Arrangement, Rating, Error, Float; the 7 variants are built; Rating fields duty, t_hot_out, t_cold_out are read; `#[non_exhaustive]` on Arrangement and Error; InvalidInput, NoValue, NoConvergence; `Sealed` and the 10 constants in src/float.rs. The external-impl compile-fail check of D1.3 is not run (no compile-fail harness); the seal is checked by text only. |
| D1.4, D1.5, D1.6, D1.7 | yes | `d1_4_spec_signatures_equal_public_fns`: 37 spec names equal the 37 `pub fn` of src/, and each of the 37 spec signatures equals the source signature (white space, trailing commas and `crate::` ignored). D1.5 to D1.7 functions exist on their module path (shell_tube, flow, lmtd, correction, rating, crossflow_unmixed, crossflow_mixed). They are not re-exported at the root: see the D6.1 gap. |
| D1.8 | SKIPPED | Upstream `ht` module index not available (no download). |
| D1.9 | SKIPPED | Not checked in this row (README "plate" text not read). |
| D1.10 | yes | `d1_10_d6_9_d7_4_source_hygiene`: no `todo!(` or `unimplemented!(` in src, capi/src, wasm/src. Module docs contain no "stub" (grep). |
| D1.12 | yes | `d1_types_dependencies_and_version`: `[dependencies]` is `libm = "0.2"` only, no dev-dependencies, `publish = false`. |
| D1.13 | yes | Same test: `#![forbid(unsafe_code)]` and `#![cfg_attr(not(feature = "std"), no_std)]` in src/lib.rs. The no-default-features build is run by the gate. |
| D1.14 | yes | Same test: `VERSION` has the doc line and equals `CARGO_PKG_VERSION`. |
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
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D5.19, D5.20 | SKIPPED | The gate runs the binding tests (C, wasm, Go, Python and others). The per-function and error-variant inventory per binding is not done; no absent or open binding is graded as missing. |
| D6.1 | no (doc gap) | The rustdoc of each `pub fn` has Usage with units or unit-free quantities, Errors and Examples (`d6_every_public_fn_has_example_and_errors`, and src/lib.rs says the crate is unit-neutral). Gaps: (a) the per-function docs give no citation and no f32 rule (see D6.2, D6.4); (b) src/lib.rs says "Each public function is re-exported at the crate root (design point C11)", but the 15 functions of D1.5 to D1.7 (series_*, *_temperatures_at, p_and_r, mean_temperature_difference, ua_from_temperatures, correction_factor, ntu, size_ua, crossflow_unmixed_effectiveness_approx, crossflow_both_mixed_peak, crossflow_both_mixed_ntu) are only on their module path. |
| D6.2 | no (doc gap) | `grep -rn "rounds once\|caller's number type\|computes in f64" src`: no match. No function states which f32 rule it uses. |
| D6.3 | yes | `d6_every_public_fn_has_example_and_errors`: each of the 37 `pub fn` has a `# Examples` section with a code block; the gate runs `cargo test --doc`. |
| D6.4 | no (doc gap) | Citations are in the module docs only (`grep -c "Shah\|textbook\|no source text"`: 16 hits in 9 module files), not in each function doc, and the docs do not give the `read` value. No locator is written anywhere, so no unread locator exists. |
| D6.5 | yes | Each `pub fn` doc has `# Errors` naming the variant and the argument (same test; sample read of lmtd.rs: `InvalidInput` names the first nonfinite temperature, `NoValue` gives the reason). Exhaustive match with D3 not done. |
| D6.6 | SKIPPED | README and binding guide lists not compared in this row. |
| D6.7 | yes (doc finding) | PLAN.md lines 34 and 35: "Release 0.1 has no inverse for it" (both-mixed crossflow). spec/both_mixed_inverse.yaml and `crossflow_both_mixed_peak`, `crossflow_both_mixed_ntu` exist and are implemented. This is a documentation finding, not a code finding; PLAN.md is not edited by this row. |
| D6.8 | SKIPPED | docs/validation-report.json counts not recounted in this row (the gate compares the file). |
| D6.9 | yes | `d1_10_d6_9_d7_4_source_hygiene`: no `/home/` or `/data/` path in src, capi/src, wasm/src. docs, go and python not scanned. |
| D6.10 | yes | Each of the 16 specs has a `citations` entry with a source (`grep "  - source:" spec/*.yaml`); numpy and scipy are cited in the specs that use route X. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: files match tests/fixtures/MANIFEST. |
| D7.2, D7.3 | SKIPPED | The assert sample and the tolerance audit against C9 are not done in this row. |
| D7.4 | yes | `d1_10_d6_9_d7_4_source_hygiene`: no ignore attribute without a reason in tests/*.rs. |
| D7.5 | yes | D7.9 scratch run: every changed function is called by a test file that fails; `d3_1_*` and the per-module test files hold the error-path tests. Not graded for each of the 37 functions. |
| D7.6, D7.7 | SKIPPED | Fixture row counts per function not recounted in this row. |
| D7.8 | SKIPPED | No mutation tool run here; tests/mutants_2_crossflow_mixed.rs and tests/mutants_4_correction.rs exist, the docs/mutants summary was not read. |
| D7.9 | yes | Scratch copy: `git archive -o target/sverif-scratch/base.tar HEAD`, extracted under target/sverif-scratch (ignored; the base is not changed). Bodies replaced by a constant after the input checks in 5 functions: counterflow_effectiveness (`value(T::ZERO)`), parallel_flow_lmtd (`value(T::ZERO)`), p_and_r (`Ok([T::ZERO, T::ONE])`), mean_temperature_difference (`value(T::ZERO)`), series_parallel_effectiveness (`value(unit_effectiveness)`). Command: `cargo test --offline -j 2 --no-fail-fast --manifest-path target/sverif-scratch/Cargo.toml -p ricemath-ht-hx --tests`. Output (summary lines): lib 2 failed; correction_any 2 failed; crossflow_unmixed 2 failed; doc_examples 3 failed; flow 5 failed; flow_inverse 1 failed; flow_profiles 1 failed; lmtd 2 failed (replay_f64, replay_f32); mean_difference 3 failed; rating 3 failed; series_units 2 failed (0 passed); sizing 1 failed; sverif 5 failed. Each of the 5 functions makes at least one test of its own file fail. |
| D7.10 | yes | `tools/gate.sh` exits 0, last line `GATE GREEN` (see Gate result). |

Gate result: `bash tools/gate.sh` exits 0 and its last line is `GATE GREEN` (Rust, C, Go, wasm, Excel XLL and the other steps). This run used the default TMPDIR and XDG_CACHE_HOME, because the environment-prefixed form of the command was not permitted in this session. The Wine failure of the first check did not occur again.

## Findings
F1, grade B, still open: the audit is not complete. Closed part: D2.1, D2.2, D2.6, D2.8, D2.10, D2.11, D2.12, D2.14, D2.15, D2.16, D2.18, D2.22 and D7.10 are now yes (evidence in the table). Open part: route S and route X, 120-digit runs, the both-mixed arrangement in correction_factor and size_ua, profile functions, the 200-point approximation grid (D2), the D3 and D4 clause audit, the binding inventory (D5), the documentation review (D6) and the mutation checks (D7). No check showed a wrong value; this is an audit limitation, not a code fault, so there is no ignored failing test. The follow-up rows are in docs/sverif/followups.md.

Row HX-SVERIF-FIX-R2-5 (scope, documentation, test meaning): D1.1 to D1.7, D1.10, D1.12 to D1.14, D6.3, D6.5, D6.7, D6.9, D6.10, D7.4, D7.5 and D7.9 are now yes, checked by five new tests in tests/sverif.rs (`cargo test --offline --locked -j 2 --test sverif`: 27 passed, 0 failed) and by a scratch-body run. Documentation gaps found (grade C for the docs, no code fault): (1) PLAN.md lines 34 and 35 say release 0.1 has no both-mixed inverse, but spec/both_mixed_inverse.yaml, `crossflow_both_mixed_peak` and `crossflow_both_mixed_ntu` exist (D6.7; PLAN.md is not edited by this row); (2) no function doc states its f32 rule (D6.2); (3) function docs carry no citation with a `read` value, only module docs name the source (D6.4); (4) src/lib.rs says every public function is re-exported at the root, but 15 functions of D1.5 to D1.7 are only on their module path (D6.1). Still open in this group: D1.8, D1.9, D6.6, D6.8, D7.2, D7.3, D7.6, D7.7, D7.8.

SVERIF: B 2026-12-07 d252f2d6d9298e61818b71dded6cf70988cc5173
