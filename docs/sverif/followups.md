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
