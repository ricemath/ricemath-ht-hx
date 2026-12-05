Address the post-check line budget finding in the existing Excel documentation row.
Read the plan and repository rules, then inspect the example and documentation tests.
Reduce TypeScript size while preserving observable documentation checks.
Run the focused Excel tests and the declared project gate.
The reported 433 lines match the document, example, tests and README addition; simplify the example and keep its checked source block synchronized.
The simplified example preserves all seven output rows; all five documentation tests and example formatting pass. Tightened redundant prose to leave room under the total line budget.
Example ESLint, formatting and baseline documentation tests pass; the full gate has passed prerequisite checks and is running the Rust suite.
The gate reached Go staticcheck but its host cache was read-only; rerun with XDG_CACHE_HOME in target/cache, without repository configuration changes.
All 43 Excel Node tests pass, including 5,086 replay rows; the row files now total 385 lines including the README bullet. Gate rerun is progressing with a writable cache.
The writable-cache rerun passed Go static analysis and race tests; awaiting the remaining language checks and final Excel build.
The gate passed MATLAB replay (10,082 rows, zero differences) and reached final Excel metadata, type, lint and build checks.
Complete: full gate exits 0 with GATE GREEN using XDG_CACHE_HOME=target/cache; all 43 Excel tests pass, example output is unchanged, and task files total 385 lines (397 including these notes).
