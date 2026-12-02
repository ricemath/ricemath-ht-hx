I will inspect the repository plan and the named lint regression before changing behavior.
I will reproduce the source-hash refresh failure and identify its cause.
I will add targeted regression coverage and make the smallest authorized fix.
I will run focused tests and tools/gate.sh, preserving numerical fixture outputs.
The focused test passes on checked-in fixtures; dense fixture overlays retain the original manifest, causing the temporary source-refresh command to reject mismatched fixture hashes. I will cover this setup and normalize only the temporary manifest.
Added a replacement-fixture regression and observed the original rejection (fixture changed). The temporary baseline fix now passes both refresh cases while preserving rejection of later tampering; numerical sources and fixtures remain unchanged. Running the full gate next.
The full gate has passed fixture/spec checks, formatting, clippy, lint checks and C release checks; workspace tests are now building. The fix is confined to tests/lint_standard.rs and these required notes.
Workspace tests passed, including both refresh cases; the validation report matched exactly. The gate is running the no_std host suite and remaining documentation/C checks.
Completed: tools/gate.sh exited 0 with final line GATE GREEN, including no_std host/target and C checks. The cause was a stale manifest in temporary test setup after fixture replacement; check_source_hash_refresh now establishes a consistent isolated baseline and covers replacement fixtures without changing numerical code, tolerances or repository fixtures.
