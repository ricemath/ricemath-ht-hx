KEY_TAIL: SVERIF-FIX-1-RERUN-CHECKS
TITLE: Hx SVERIF fix 1: finish the independent SVERIF checks
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Extend tools/sverif/fresh_points.py beyond its seven sampled functions, regenerate tests/sverif/generated/fresh_points.tsv, retain and extend tests/sverif.rs, complete the per-function/error binding inventory, turn each SKIPPED statement of the report into yes or no, and add `#[ignore = "SVERIF F<n>: ..."]` tests for each finding of grade C, D or F. Files it may change: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all public functions, when the generator and fresh replay run, then every function has 3 to 6 non-fixture inputs in both types and its documented route bound passes in tests/sverif.rs.
2. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
3. Given the report, when every DOD check is repeated, then each statement has evidence and each SKIPPED result names its unavailable tool or source; the binding inventory identifies every uncovered function and error variant.
