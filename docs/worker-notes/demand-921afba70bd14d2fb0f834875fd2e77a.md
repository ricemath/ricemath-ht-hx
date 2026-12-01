Complete the remaining heat-exchanger how-to pages and guide index.
Match the existing guides and use only repository specifications for claims.
Mirror every new Rust example in tests/doc_examples.rs and verify local links.
Run focused documentation tests and the declared gate before handoff.
Read all five part-1 guides, correction/rating specs and validation results; added link and task-coverage checks before writing the two missing pages. CodeGraph has no indexed Rust symbols, so repository files supply context.
- 2026-12-01T18:39:35Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-921afba70bd14d2fb0f834875fd2e77a.md, tests/doc_examples.rs.
Confirmed both new checks fail before the docs change. Wrote the two remaining guides, all-task index and search map; mirrored both Rust examples and fixed the README index destination.
Focused documentation suite passes all 13 tests in under one second; all README and guide links resolve locally. Full offline gate is running, including clippy and both feature modes.
Complete: both remaining guides, seven-page index and question/synonym map, README link fix, runnable examples and link/coverage checks are written. All 13 documentation tests pass; tools/gate.sh exited 0 with GATE GREEN, including host no_std and microcontroller builds.
