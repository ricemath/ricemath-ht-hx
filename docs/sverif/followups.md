KEY_TAIL: SVERIF-FIX-1-RERUN-CHECKS
TITLE: Hx SVERIF fix 1: run the SVERIF-2 checks where Python and cargo work
SIZE: m
DEPENDS_ON: none
TEXT: Finding F1 of docs/sverif/report.md. Run tools/sverif/fresh_points.py, write tests/sverif/generated/fresh_points.tsv, compile and run tests/sverif.rs, fix any wrong test, turn each SKIPPED statement of the report into yes or no, and add `#[ignore = "SVERIF F<n>: ..."]` tests for each finding of grade C, D or F. Files it may change: tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, tools/sverif/fresh_points.py, docs/sverif/report.md, docs/sverif/followups.md. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a machine with python3, mpmath and cargo, when the script runs, then tests/sverif/generated/fresh_points.tsv exists and its first line names tools/sverif/fresh_points.py, the date and the mpmath version.
2. Given the head, when `cargo test --offline --test sverif` runs, then every test that is not ignored passes.
3. Given the report, when it is read, then no statement of dod.md is SKIPPED for a missing tool that the machine has.
