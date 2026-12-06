# SVERIF-2 report: check of the code against docs/sverif/dod.md

Base commit: 11b3c5e63760bf7c5b6e7787765ff9f7d853b774. Date: 2026-12-06.
The retained formatting failure and subsequent Clippy and Python lint failures are repaired, including all three Pyright tuple/annotation errors and Refurb FURB142. The audit remains limited as recorded below; a passing gate does not certify every DOD statement.

## Tools and validation
Python and Cargo are available. `pyright tools/sverif/fresh_points.py`: 0 errors, 0 warnings; Refurb and Ruff pass. `target/sverif-venv/bin/python3.13 tools/sverif/fresh_points.py --out target/sverif-fresh-check.tsv` followed by `cmp` reproduces the committed TSV byte for byte; the generic venv interpreter selects Python 3.14 and cannot load the cached NumPy extensions. The default Python lacks the oracle packages; cached mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 run with Python 3.13 in `target/sverif-venv`. No oracle-package download was used; all numerical packages came from the local cache. `cargo public-api` is missing; the fallback is the root re-exports. `cargo llvm-cov` is installed, but `cargo llvm-cov --offline --locked -j 2 --summary-only --test sverif` could not run: llvm-tools-preview is missing and its automatic installation failed with read-only filesystem (exit 1). Coverage is SKIPPED, never correctness evidence. The upstream `ht` source and printed source text remain unavailable; no upstream result is claimed.

`cargo test --offline --locked -j 2 --test sverif`: 19 passed, 0 failed, 0 ignored, 0.02 s. This includes all 15 retained tests, the added fresh replay and three shared-helper tests. `cargo test --offline --locked -j 2 --test sverif -- --ignored`: 0 tests, 19 filtered out, exit 0. No C/D/F numerical finding was established, so no ignored regression test is justified.

The generator emitted 38 fresh input pairs for six effectiveness functions and the log mean, with independently calculated references for f64 inputs and f32-rounded inputs. The replay uses `tests/common/mod.rs` bounds (16, 32 or 128 eps times oracle magnitude). Its header test fails on a missing file. Both float roundings are checked against fixture inputs by the generator. Other public functions and the larger DOD grids remain unverified by fresh points.

## Statements
Each statement id is listed below. A grouped SKIPPED result applies to every id in that group; partial checks in its evidence do not establish the full statement.

| ids | result | evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.12, D1.13, D1.14 | SKIPPED | `tools/check_specs.py`: 16 specs, 37 functions, 37 implemented, all consistent. Root re-exports read; exhaustive signatures/types not independently checked. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18, D2.19, D2.20, D2.21, D2.22 | SKIPPED | 38 new input pairs replay successfully in f64 and f32. Counts, extra functions, route S and upstream comparison required by the full statements remain unchecked. |
| D3.1, D3.2, D3.3, D3.4, D3.5, D3.6, D3.7, D3.8, D3.9, D3.10, D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21, D3.22, D3.23, D3.24, D3.25, D3.26, D3.27, D3.28 | SKIPPED | Retained `d3_*` tests pass; these sample arguments and types and do not establish every clause of every statement. |
| D4.1, D4.2, D4.3, D4.4, D4.5, D4.6, D4.7, D4.8, D4.9, D4.10, D4.11, D4.12, D4.13, D4.14, D4.15, D4.16, D4.17, D4.18, D4.19, D4.20, D4.21, D4.22, D4.23, D4.24, D4.25, D4.26, D4.27 | SKIPPED | `d4_properties_grid`, `d4_9_round_trip_counterflow`, `d4_15_equal_capacity_mixed_agree` pass; larger grids and other properties remain unchecked. |
| D5.1, D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.10, D5.11, D5.12, D5.13, D5.14, D5.15, D5.16, D5.17, D5.18, D5.19, D5.20 | SKIPPED | The gate exercises existing binding tests. An independent per-function and error-variant inventory across the five base surfaces remains unchecked; no absent/open binding is graded as missing. |
| D6.1, D6.2, D6.3, D6.4, D6.5, D6.6, D6.7, D6.8, D6.9, D6.10 | SKIPPED | `python3 -I tools/lint/check_fn_docs.py`: public function rustdoc sections OK. Full units/range/citation/f32-policy review remains unchecked. PLAN.md still says no both-mixed inverse, while spec/both_mixed_inverse.yaml exists (documentation discrepancy, not a code failure). |
| D7.2, D7.3, D7.4, D7.5, D7.6, D7.7, D7.8, D7.9, D7.10 | SKIPPED | Fixture MANIFEST and lint checks pass. Mutation/scratch-body checks and the remaining semantic test audit have not been performed. |
| D1.11 | yes | `python3 -I tools/check_specs.py`: 16 specs, 37 functions, 37 implemented, all consistent. |

| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match tests/fixtures/MANIFEST; oracle source and fixture digests unchanged. |

Gate result: rerun with the requested local TMPDIR and XDG_CACHE_HOME after the post-check fixes: `tools/gate.sh` exits 1 during the Excel XLL Wine harness, after Rust, C, Go and wasm checks pass (wasm: 10082 fixture rows with equal bits). Wine reports `wineserver: mkdir <runtime socket directory>: Read-only file system` (path redacted). Repeating with a workspace-local XDG_RUNTIME_DIR has the same result; private mount namespaces are unavailable. D7.10 is SKIPPED because this environment cannot run the Wine harness; no GATE GREEN result is claimed.

## Findings
F1, grade B: the grouped SKIPPED statements lack a complete independent audit. Some required sources are unavailable; the fresh-point and binding inventories also remain incomplete. The proof is the 38-point/seven-function generator and the limited test inventory above, versus the counts and functions in D2/D5. This is an audit limitation, not evidence of a wrong function. Follow-up SVERIF-FIX-1-RERUN-CHECKS retains the unfinished checks.
The retained gate failure was `cargo fmt --all --check` on the fresh-file path. After formatting, Clippy reported `needless_pass_by_value` twice, `items_after_statements` and `assert_is_empty`; Ruff reported import, date, deterministic-input and layout issues. All are corrected without library, binding, spec, fixture or shared-helper changes.

SVERIF: B 2026-12-06 11b3c5e63760bf7c5b6e7787765ff9f7d853b774
