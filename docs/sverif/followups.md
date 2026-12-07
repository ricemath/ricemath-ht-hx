KEY_TAIL: SVERIF-FIX-R2-1-ROUTE-X-ROUTE-S-HIGH-DIGITS
TITLE: Hx SVERIF fix R2 1: add route X, route S and 120-digit checks to the fresh points
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D2.3, D2.4, D2.5, D2.7, D2.9 and D2.21. Extend tools/sverif/fresh_points.py with route X (scipy.special.gammainc, scipy.optimize.brentq, numpy float64 forms), route S for the 1-2 shell (matrix exponential), crossflow unmixed NTU up to 1e6, and the both-mixed and log mean oracles at 120 digits. Add the new columns or rows to the committed TSV and replay them in tests/sverif.rs. There is no ignored test to turn on; a value outside its bound is a new C/D/F finding with its own ignored failing test.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the generator, when it runs twice, then the TSV is byte-identical and its header names the mpmath, numpy and scipy versions.
2. Given the TSV, when `cargo test --offline --test sverif` runs, then the route X rows of D2.4, D2.5 and D2.21 pass within 1e-6 relative of scale.
3. Given the shell rows, when the route S column is replayed, then shell_tube_effectiveness and shell_tube_ntu agree for N = 1, 2, 3, 5, 8.
4. Given docs/sverif/report.md, when it is read, then D2.3, D2.4, D2.5, D2.7, D2.9 and D2.21 are yes with evidence or SKIPPED with the missing tool named.

KEY_TAIL: SVERIF-FIX-R2-2-D2-MISSING-POINTS
TITLE: Hx SVERIF fix R2 2: add the missing D2 points (both-mixed, profiles, approximation grid)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D2.13, D2.17, D2.19 and D2.20. Add both-mixed points to correction_factor and size_ua, a check that correction_factor for ShellTube equals shell_tube_correction_factor, temperature profile cases at z = 0.1, 0.5, 0.9 against mpmath.quad, and the 200-point approximation grid with the absolute 0.04 bound. There is no ignored test to turn on; a value outside its bound is a new C/D/F finding with its own ignored failing test.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the TSV, when `fresh_points_cover_every_function` runs, then correction_factor and size_ua have points for all 7 arrangements.
2. Given the profile rows, when tests/sverif.rs replays them, then every profile function agrees with the route S integral at 5 cases and 3 z values.
3. Given the 200-point grid, when it is replayed, then crossflow_unmixed_effectiveness_approx stays within absolute 0.04 of the exact series.
4. Given docs/sverif/report.md, when it is read, then D2.13, D2.17, D2.19 and D2.20 have a result with evidence.

KEY_TAIL: SVERIF-FIX-R2-3-EDGES-AND-PROPERTIES-AUDIT
TITLE: Hx SVERIF fix R2 3: audit every clause of D3 and D4
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D3.1 to D3.28 and D4.1 to D4.27. Check each clause with a test in tests/sverif.rs (edges, errors, argument names, property grids at the sizes of dod.md) and record a result per statement. There is no ignored test to turn on; a failing clause is a new C/D/F finding with its own ignored failing test and recorded output.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes and each new test runs in under 5 seconds.
2. Given docs/sverif/report.md, when it is read, then each D3 and D4 statement has its own row with yes, no or SKIPPED and its evidence.
3. Given an ignored test, when it is read, then it names a C/D/F finding of the report and fails when run.

KEY_TAIL: SVERIF-FIX-R2-4-BINDING-INVENTORY
TITLE: Hx SVERIF fix R2 4: per-function and error-variant inventory of the bindings
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D5.1 to D5.20. For each binding present on the base (C, wasm, Go, Python and the others in the repository), list the public functions and error variants that its replay tests cover, compared with the 37 functions of spec/. Do not grade an open or absent binding as missing. Record the result in the report; change no binding file.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each binding of the base, when its tests and function list are read, then docs/sverif/report.md names every uncovered function and error variant with evidence.
2. Given docs/sverif/report.md, when it is read, then each D5 statement has its own result with evidence.
3. Given the head, when src/ and the binding folders are compared with the base, then no line is changed.

KEY_TAIL: SVERIF-FIX-R2-5-SCOPE-DOCS-TEST-MEANING
TITLE: Hx SVERIF fix R2 5: check scope, documentation and test meaning (D1, D6, D7)
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md, statements D1.1 to D1.10, D1.12 to D1.14, D6.1 to D6.10 and D7.2 to D7.9. Check the public signatures and types against spec/ from the root re-exports (cargo public-api is not available), review units, ranges, citations and the f32 policy in the docs, and do the mutation and scratch-body checks in a temporary copy. Record the PLAN.md and spec/both_mixed_inverse.yaml discrepancy as a document finding; do not edit PLAN.md.
Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the root re-exports and spec/, when they are compared, then docs/sverif/report.md gives D1.1 to D1.14 a result with evidence.
2. Given the rustdoc of each public function, when it is reviewed, then each D6 statement has a result and each gap is named.
3. Given a scratch body for a public function, when the tests run on it, then at least one test fails, and the report records the command and its output for D7.2 to D7.9.
