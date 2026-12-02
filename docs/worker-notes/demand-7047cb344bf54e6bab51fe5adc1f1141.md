Reduce the existing Go replay and mixed-crossflow implementation to the 400-line budget.
Keep formulas, tolerance rules, error checks and test coverage intact; reuse shared helpers.
Run focused race tests, the replay mutation check and the project gate.
The launcher owns commits; this session only changes working-tree files.
Shared one-mixed closed-form validation; next consolidate replay bookkeeping and solver cases without changing bounds.
Focused race tests pass, including both mutation factors and missing-row rejection. Initial shared formula helper saved too little; concentrating on reusable replay checks and table-driven solver tests.
Replaced duplicate solver endpoint updates with indexed pairs, preserving growth limits and Illinois arithmetic. Replay now canonicalizes error kind/name once.
Focused tests remain green after refactoring. Line savings remain insufficient for 400; evaluating a smaller replay representation before the final gate.
Consolidated solver cases into a table, retaining rising/falling, endpoint, growth, propagated-error and jump checks. Continuing size reduction; no fixture tolerances changed.
Gate passed Rust/C checks, then staticcheck hit a read-only default cache. Retrying with all Go lint/build caches under /tmp. The 400-line budget is still unresolved.
Kept the original one-mixed arithmetic order after rejecting flag dispatch as an unhelpful abstraction. Canonical error matching now also rejects unrelated errors whose text resembles an expected category.
Go lint rejected the indexed solver for complexity and the compact pass-count conversion. Restored the original solver and checked conversion; retained table-driven tests and shared replay error matching.
Final review: five Go files total 657 lines (610 nonblank), still above 400. Focused race tests and mutation guards pass. Restored the existing lint-compatible interval check after the solver restore selected an older revision.
- 2026-12-02T18:40:37Z launcher: no commit for 60 s; 571 s elapsed. Files changed so far: docs/worker-notes/demand-7047cb344bf54e6bab51fe5adc1f1141.md, go/crossflow_mixed.go, go/crossflow_mixed_test.go, go/replay_test.go, go/solve.go, go/solve_test.go.
Stopped with GATE GREEN (exit 0), including Go lint, full race tests and all cross builds. Both mutation factors are rejected. RESULT PARTIAL: the five Go files remain at 657 total/610 nonblank lines, exceeding the required 400-line budget; further structural reduction remains.
