KEY_TAIL: SVERIF-FIX-1-RERUN-CHECKS
TITLE: Hx SVERIF fix 1: finish the independent SVERIF checks
SIZE: m
DEPENDS_ON: none
TEXT:
Finding F1 of docs/sverif/report.md: finish the independent audit left SKIPPED in that report. Extend the seven-function fresh-point harness to every public function, the required DOD counts and branches, and independent routes where available. Complete the per-function and error-variant inventory for the binding surfaces present on the base; do not grade an absent or open binding as missing. Retain all passing tests. There are currently no ignored tests to enable; any new C/D/F finding needs its own ignored failing regression and recorded output.
Files allowed to change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md and docs/sverif/followups.md. Keep library, binding, spec, fixture, shared-helper and oracle sources unchanged; add no dependency. Tests run under one minute, with each new test under five seconds. No whole-board read or Petri change.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all public functions, when the generator and tests/sverif.rs fresh replay run, then every function has 3 to 6 non-fixture inputs in both types and passes its documented route bound, with additional points where dod.md requires larger counts.
2. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes and each ignored regression names a C/D/F finding in docs/sverif/report.md and fails when run.
3. Given the base binding surfaces, when their replay tests and function lists are audited, then docs/sverif/report.md names each uncovered function and error variant with evidence, without treating an open or absent binding as missing.
4. Given docs/sverif/report.md, when every DOD check is repeated, then each statement has evidence and each SKIPPED result names its unavailable tool or source.
