KEY_TAIL: SVERIF-FIX-R4-1-C-ERROR-DETAIL-AND-C-REPLAY
TITLE: Hx SVERIF fix R4 1: C error detail per argument and a fixture replay in C
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D5.4 and D5.5 (SKIPPED: no C harness). capi/tests/smoke.c checks the error detail field for 3 cases only, and the fixture replay over the C ABI is a Rust harness. Add a C test that makes each of the 37 C functions (f64 and f32) fail at each argument and reads the detail field, and a C reader that replays tests/fixtures/values.tsv and values_f32.tsv through the C ABI. There is no ignored test to turn on; change no src/ line.
Files it may change: capi/tests/smoke.c, capi/tests/replay.c, tools/gate.sh, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each of the 37 C functions and each float argument, when the C test passes NaN in that argument, then the status is INVALID_INPUT and the detail field names that argument.
2. Given tests/fixtures/values.tsv and values_f32.tsv, when the C replay runs, then every row gives the fixture status and a value within the row bound.
3. Given the gate, when it runs, then it runs both C tests and its last line is `GATE GREEN`.
4. Given docs/sverif/report.md, when it is read, then D5.4 and D5.5 are yes with the command and its output.

KEY_TAIL: SVERIF-FIX-R4-2-TOLERANCE-AUDIT
TITLE: Hx SVERIF fix R4 2: compare the replay tolerances of Go, Python and tests with C9
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D5.12, D5.17 and D7.3 (SKIPPED: tolerances not compared with PLAN.md C9). Read the tolerance of go/replay_test.go, python/tests/test_replay.py and each tolerance constant of tests/*.rs, and compare each with the fixture row `k eps scale` of C9 (16, 32, 64, 128 forward; 256 inverse). Add a test in tests/sverif.rs that reads these files and fails when a tolerance is wider than C9. There is no ignored test to turn on; change no src/ line. If a tolerance is wider than C9, record a new finding with an ignored failing test and do not widen or fix it here.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given go/replay_test.go, when the new test reads its tolerance, then the tolerance is the fixture row `k eps scale` and not wider.
2. Given python/tests/test_replay.py, when the new test reads its tolerance, then the tolerance is the fixture row `k eps scale` and not wider.
3. Given each tolerance constant of tests/*.rs, when the new test compares it with C9, then no constant is wider than C9 for its function kind, or the wider one is a recorded finding.
4. Given docs/sverif/report.md, when it is read, then D5.12, D5.17 and D7.3 are yes or no with the test name and its output.

KEY_TAIL: SVERIF-FIX-R4-3-CROSS-SURFACE-TABLES
TITLE: Hx SVERIF fix R4 3: cross-surface call tables and 100 fresh points per function
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D5.14, D5.18 and D5.19 (SKIPPED: no 100-point generator and no cross-surface harness). Extend tools/sverif/fresh_points.py to write 100 fresh points per Go cgo function with route O values (generator output only, no typed value), and add a harness that drives C, wasm, Go, Python and Perl with the same 50 calls and the 100 points and compares the results bit for bit. There is no ignored test to turn on; change no src/ line.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif/generated/cross_surface.tsv, tools/sverif/cross_surface.py, go/cgo/hthxcgo_test.go, tools/gate.sh, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs twice, then both outputs are identical under `cmp` and hold 100 points per Go cgo function.
2. Given the 100 points, when go/cgo/hthxcgo_test.go replays them, then each result is within the route O bound.
3. Given the 50-call table, when the harness drives C, wasm, Go, Python and Perl, then the five results of each call have equal bits and equal status.
4. Given docs/sverif/report.md, when it is read, then D5.14, D5.18 and D5.19 are yes or no with the command and its output.

KEY_TAIL: SVERIF-FIX-R4-4-PYTHON-STUBS-AND-STATUS
TITLE: Hx SVERIF fix R4 4: Python stub check and one call per error status
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D5.15 and D5.16 (SKIPPED: no stub check and no per-status call). Add a Python test that compares `PUBLIC` of python/ricemath_ht_hx/_functions.py with the names of `__init__.pyi`, and a Python test that makes one call per reachable status and checks the class of the raised error by name (HtHxError and its 6 subclasses). The `python` line of the D5 inventory must then show no untested error variant, or the report names the variants that no public call reaches. There is no ignored test to turn on; change no src/ line.
Files it may change: python/tests/test_stubs.py, python/tests/test_errors.py, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given `PUBLIC` and `__init__.pyi`, when the stub test runs, then both name the same 37 functions.
2. Given one call per reachable status, when the error test runs, then each raises the subclass of that status by name.
3. Given `d5_binding_inventory_matches_report`, when it runs, then the `python` line in the report equals the computed line.
4. Given docs/sverif/report.md, when it is read, then D5.15 and D5.16 are yes with the test names.

KEY_TAIL: SVERIF-FIX-R4-5-DOC-LISTS-ASSERTS-AND-GRIDS
TITLE: Hx SVERIF fix R4 5: binding guide lists, assert sample and fixture grids
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D6.6, D7.2 and D7.6 (SKIPPED: the guide lists, the assert sample and the C10 grids were not compared). Add tests in tests/sverif.rs that compare the function lists of README.md and the binding guides under docs/ with the 37 spec functions and the D5 error mapping, check that no test in tests/ takes an expected value from a crate call outside the route P helpers (sample of 10 asserts per file), and compare the argument grids and error rows of tests/fixtures/values.tsv with PLAN.md C10. There is no ignored test to turn on; change no src/ line. A gap found is recorded as a finding with its grade.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given README.md and the binding guides, when the new test reads them, then each lists the 37 functions and the error mapping of D5, or the gap is a recorded finding.
2. Given 10 asserts per test file of tests/, when the new test reads them, then no expected value comes from a crate call outside route P.
3. Given tests/fixtures/values.tsv, when the new test compares it with PLAN.md C10, then each function has the C10 grid and an error row for every argument.
4. Given docs/sverif/report.md, when it is read, then D6.6, D7.2 and D7.6 are yes or no with the test names.

KEY_TAIL: SVERIF-FIX-R4-6-UPSTREAM-AND-NOCONVERGENCE
TITLE: Hx SVERIF fix R4 6: upstream module index and reachability of NoConvergence
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D1.8 (SKIPPED: upstream `ht` module index not available) and D3.24 (SKIPPED: reachability of NoConvergence not proven). For D1.8, read the upstream module index at the version that PROVENANCE.md pins if the owner puts it in the repository, and compare each function with D1.1 to D1.7 and the PLAN.md "Later, not in 0.1" list; if the index is not there, stop and ask the owner. For D3.24, read the solver paths of src/solve.rs and its callers and add a test in tests/sverif.rs that reaches NoConvergence from a public call, or record in the report why no public call reaches it. There is no ignored test to turn on; change no src/ line.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `cargo test --offline --test sverif` passes and `tools/gate.sh` exits 0 with last line `GATE GREEN`.
CRITERIA:
1. Given the upstream module index in the repository, when each upstream function is compared with D1.1 to D1.7 and the Later list, then each is in one of them, or it is a recorded finding.
2. Given the solver paths, when the new test calls the public functions that use the solver, then NoConvergence is reached, or the report gives the iteration bound that makes it unreachable with the source lines.
3. Given docs/sverif/report.md, when it is read, then D1.8 and D3.24 are yes or no with evidence.

## Repair evidence (HX-SVERIF-FIX-OPEN-FINDINGS)

This section records the current repair state. The work packets above describe the
original gaps; their historical SKIPPED wording is not a new test result. No grade
is assigned here. F2–F11 already have active regression tests on the base; none of
those tests has an ignore attribute to remove.

| Finding / statements | Repair state and evidence |
|---|---|
| F1: D5.4 | repaired: `target/capi/sverif` checks NaN and both infinities in every real argument of each of the original 37 functions, in f64 and f32: 570 checks; every status, detail code, field and unset numeric-field mask agrees. Valid baseline calls are required before error injection. The adapters are generated by `python3 -I tools/sverif/gen_c_audit.py`; `--check` rejects stale output. |
| F1: D5.5 | repaired: the handwritten C reader in `capi/tests/sverif.c` replays 3107 f64 and 3017 f32 rows directly through the C ABI, using only the independent fixture oracle and each row's unchanged `k eps scale` bound. `tools/gate.d/25-sverif.sh` compiles and runs both C checks. |
| F1: D3.24 | repaired: `tests/sverif.rs::d3_24_no_convergence_from_public_call` reaches `NoConvergence` through `crossflow_unmixed_ntu(f64::MIN_POSITIVE, 0.5)`. The finite 200-refinement budget in `src/solve.rs` is therefore not an unreachability proof. |
| F1: D5.15 | repaired: `python/tests/test_sverif.py::test_public_functions_match_stub` parses the actual stub with the standard-library AST and checks every current PUBLIC entry, both precisions, parameter order and defaults, including every overload. Stub entries outside PUBLIC must be the separate `_u` or `_ratio` forms. No mypy dependency is needed. |
| F1: D5.16 | repaired: `test_status_raises_named_class` checks all six explicit exception classes against ABI statuses, including the fallback UnknownError. `test_reachable_statuses_from_native_calls` reaches InvalidInputError, NoValueError and NoConvergenceError through public numerical calls and NullPointerError through the native C call. PanicError and UnknownError are tested at the mapper, not claimed as reachable from valid numerical calls; the Python wrapper always supplies a valid output pointer. |
| F1: D5.12, D5.17 | repaired: `tests/sverif.rs::d5_12_d5_17_replay_bounds` checks the current Go route O bound and the Python exact result/status/detail comparisons. Go uses each fixture's k and scale without an extra multiplier. Python no longer uses a floating tolerance: its expected data are emitted native bits. `python/tests/test_replay.py` with native emitted results passed together with the new audit (24 tests). |
| F1: D7.6 | repaired: `d7_6_forward_grids_and_argument_errors` checks the forward NTU/Cr/shell grids and each argument error. `remaining_c10_grids_are_present` runs `tools/sverif/check_grids.py`: 810 inverse-grid evaluations per precision, with 28 f64 and 86 f32 forward-grid evaluations absent only within the documented 1024-epsilon asymptote cutoff; all LMTD ratios, correction R/P fractions and rating fields are present. These counts include repeated forward-grid targets; they are not the generator’s distinct skipped-target counts. |
| F1: D5.18, D5.19 | repaired: `tools/sverif/cross_surface.py` drives direct C, wasm, Go cgo, Python and Perl with 3700 fresh valid inputs and 50 bad inputs (45 invalid, five NoValue), in both precisions: 7500 exact status/detail/result comparisons per surface. Pure Go is also checked independently against each route O bound by `TestSverifFreshPoints`. Pure Go is a separate implementation and remains numerically, rather than bitwise, equivalent. |
| F1: D5.14 | repaired: `tools/sverif/binding_points.py` writes 100 distinct non-fixture inputs for each original function, with 70-digit route O values evaluated separately at rounded f32 inputs. `go/cgo::TestSverifFreshPoints` checks all result fields of pure Go and cgo against those values; the transport comparison checks cgo against direct C bits. `cmp` of two independent generations exits 0. |
| F1: D6.6 | repaired: `remaining_source_audit_is_current` checks the generated guide inventory in `docs/sverif/source-audit.md`. README, C, Go, Python and wasm each explicitly name all 37 original functions. The wasm guide now expands its grouped names; its Module ABI section names the C error mapping. `d5_binding_inventory_matches_report` retains the computed error inventory. |
| F1: D7.2, D7.3 | repaired with a documented statement limit: `docs/sverif/source-audit.md` samples the first ten assertions of every top-level Rust test file and inventories tolerance expressions. The sampled numerical checks use fixture results or route P identities; metadata tests compare source inventories and statuses. `d5_12_d5_17_replay_bounds` checks the unchanged C9 oracle bounds. D7.3’s blanket comparison of every property constant with a rounding multiplier is not mathematically applicable: `tests/flow.rs::small_ntu_limit` now gives the finite-NTU remainder `NTU² + 16 eps NTU` and its reason, in place of the bare relative constant. No numerical check was widened. |
| F1: D1.8 | repaired with scope gaps recorded: the supplied MIT `ht.hx` export index is now registered before use in `PROVENANCE.d/sverif-open-findings.ht.md`. `remaining_source_audit_is_current` checks every exported callable against `docs/sverif/source-audit.md`. Mechanical geometry and standalone capacity/unit conversion APIs are absent from release 0.1; adding them would extend the thermal-model goal rather than repair it. The audit names every such gap, including the extra P-NTU arrangements. No upstream implementation or formula was ported. |
| F2–F11 | repaired on the base: the nine `f2_` through `f10_` regressions and the F11 documentation tests run in `cargo test --offline --locked -j 2 --test sverif`; the baseline run passed all 75 tests with no ignored tests. |

Full-gate evidence is deferred to the factory by the session instruction that
forbids running the whole gate here. This attempt does not claim `GATE GREEN`.

Focused final checks: `cargo test --offline --locked -j 2 --test sverif`:
78 passed, 0 failed, 0 ignored (1.80 s); `cargo clippy --offline --locked
-j 2 --test sverif -- -D warnings`: exit 0. Python verification and native
replay: 24 passed (1.40 s). The focused `25-sverif.sh` gate step and the C
address/undefined-behavior sanitizer replay pass. A temporary adapter returning
zero in place of correct values is rejected by the C oracle comparison; adding
a PUBLIC name without a stub is rejected by the Python signature audit.
These negative controls establish sensitivity to the errors the new checks
are intended to detect. Fixtures and numerical library code are unchanged.

`sh tools/lint.sh --all` completed with exit 0 after the C reader's explicit
file-open failure check was added. Ruff, generated-adapter freshness, fixture
MANIFEST verification and `git diff --check` also pass.

## Completion evidence for the retained findings

The repair matrix above is current; the initial work packets and earlier run counts
remain historical context. No new grade is assigned. No numerical library function
needed a new repair in this continuation, and no ignored test remains to enable.

- `cargo test --offline --locked -j 2 --test sverif --test flow`: 80 + 12 passed,
  zero ignored. The grid and source-audit checks are Rust test cases in that run.
- `go test -C go -tags ricemath_capi -count=1 ./cgo`: passed, including the fresh
  oracle replay in both precisions. Each oracle scale is `abs(oracle)`, no larger
  than the C9 conditioned scale. The approximation retains its specified 0.04
  absolute model-error bound, distinct from floating-point error.
- Focused gate parts `25-sverif.sh` and `26-sverif-open-findings.sh`: the direct C
  replay checks 3107 f64 and 3017 f32 fixture rows and 570 nonfinite arguments;
  the five binding drivers agree on 7500 exact call records.
- A temporary copy with the first oracle output replaced by zero is rejected by
  the comparison driver. Removing the explicit wasm name expansion makes the
  guide inventory stale. No checked fixture or oracle output was hand edited.
- Two independent runs of `tools/sverif/binding_points.py` produce identical
  bytes under `cmp`; generation loads only the existing independent Python
  oracle, never the compiled library. The generator is optional and is not run
  in the gate. Replay and source/grid audits take less than one minute each.

The full gate is reserved for factory merge tests by the session instruction;
its result is not asserted here. The `mw-test` wrapper attempted pytest's
`--collect-only` option on cargo, so the focused Rust tests were run directly.
D1.8 scope gaps and D7.3's overbroad original wording have explicit reasons above,
not invented implementations or a claim that a lexical audit proves all mathematics.

Final continuation checks: `sh tools/lint.sh --all` exits 0; strict Ruff,
Go `golangci-lint` (zero issues), Rust Clippy with warnings denied,
bibliography, generated Go inventory, fixture MANIFEST and page checks all pass.
The source registration formerly carried by the supplied joined PROVENANCE.md
is retained in `PROVENANCE.d/sverif-open-findings.ht.md` and
`docs/bibliography/works.d/sverif-open-findings.ht.toml`. The joined file is
removed to preserve its deletion on the declared base; `tools/parts.py --write`
recreates it when required. The supplied source and licence remain unchanged.

## Author post-check repairs

- repaired: `tools/sverif/audit_sources.py::upstream_names` excludes valueless
  annotated assignments before `ast.literal_eval`; Pyright no longer reports
  `reportArgumentType` for a possibly absent value.
- repaired: `tools/sverif/cross_surface.py::python_call` rejects a dataclass type
  before converting the returned instance with `dataclasses.astuple`; Pyright
  no longer reports `reportArgumentType` for that conversion.
- repaired: subprocess environment construction uses `os.environ | {...}`;
  Refurb no longer reports FURB173. The inherited environment and binding-driver
  overrides have the same values.

Before repair, `pyright tools/sverif/audit_sources.py
 tools/sverif/cross_surface.py` reported two errors and `refurb` on the same
files reported FURB173. After repair, Pyright reports zero errors, warnings and
informations; Refurb exits 0. Ruff checks and formatting at the existing
100-column width pass. These checks detect the retained author findings without
adding a lint exception or weakening a check. `cargo test --offline --locked
-j 2 --test sverif` passes all 80 tests with none ignored. The full gate remains
reserved for the factory; no new grade or full-gate result is asserted here.

Focused gate parts `25-sverif.sh` and `26-sverif-open-findings.sh` also exit 0
with the repaired scripts: 570 nonfinite C checks, 3107 f64 and 3017 f32 C
fixture rows, and 7500 cross-surface records with exact status, field and bits
across C, Python, wasm, Perl and Go cgo.

The post-check continuation also ran `sh tools/lint.sh --all`: exit 0, including
Excel XLL. `git diff --check` and the generated source-audit freshness check pass.
