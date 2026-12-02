Reduce the existing Go port to the authorized 400-line budget without removing required behavior.
Inspect the replay helper, solver, mixed-crossflow functions, and their tests.
Preserve fixture tolerances and error checks; run focused Go tests and the project gate.
The inherited port has 767 formatted lines. Factored repeated assertions and ordered input validation; preserve all required cases.
Focused race tests pass, including all fixture replays and both mutation factors. Continue structural reduction, with no tolerance changes.
Shared one-mixed evaluation did not reduce formatted size; replace it with simpler factoring. Focused tests still pass.
Factored Bernoulli evaluation and symmetric solver endpoint updates. Run fixture and solver tests after each numerical change.
