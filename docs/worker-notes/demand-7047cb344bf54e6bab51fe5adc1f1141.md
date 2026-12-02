Reduce the existing Go port to the authorized 400-line budget without removing required behavior.
Inspect the replay helper, solver, mixed-crossflow functions, and their tests.
Preserve fixture tolerances and error checks; run focused Go tests and the project gate.
The inherited port has 767 formatted lines. Factored repeated assertions and ordered input validation; preserve all required cases.
Focused race tests pass, including all fixture replays and both mutation factors. Continue structural reduction, with no tolerance changes.
Shared one-mixed evaluation did not reduce formatted size; replace it with simpler factoring. Focused tests still pass.
Factored Bernoulli evaluation and symmetric solver endpoint updates. Run fixture and solver tests after each numerical change.
- 2026-12-02T18:27:02Z launcher: no commit for 60 s; 420 s elapsed. Files changed so far: docs/worker-notes/demand-7047cb344bf54e6bab51fe5adc1f1141.md, go/crossflow_mixed.go, go/crossflow_mixed_test.go, go/replay_test.go, go/solve.go, go/solve_test.go.
Confirmed bloat is measured against the earlier partial port. Consolidated fixture lookups; retained strict error names and all replay routes.
- 2026-12-02T18:28:32Z launcher: no commit for 60 s; 510 s elapsed. Files changed so far: docs/worker-notes/demand-7047cb344bf54e6bab51fe5adc1f1141.md, go/crossflow_mixed.go, go/crossflow_mixed_test.go, go/replay_test.go, go/solve.go, go/solve_test.go.
Restored the original scalar solver because symmetric factoring did not save formatted lines. Required fixtures and mutations still pass; the line budget remains unresolved.
Actual Cmax effectiveness 1 + 2^-40 mutation makes TestCrossflowReplay fail with failed rows; restored immediately. Gate first run reached Go staticcheck but its default cache was read-only; rerun with writable cache.
Focused race tests, all fixture replays, and both mutation guards pass. The five formatted Go files are reduced from 767 to 677 lines; further reduction is still required to meet the 400-line task budget.
Stopped with partial budget reduction: tools/gate.sh exits 0 and ends GATE GREEN; fixtures are unchanged, numerical tests pass, and the 400-line cap remains unmet. No git write was attempted.
