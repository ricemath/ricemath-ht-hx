Plan: add src/uncertain.rs (types) and _u functions for the part-1 functions, starting with the types and the simplest functions.
Reading AGENTS.md, docs/uncertainty-scope.md and src/crossflow_mixed.rs first.
Done: src/uncertain.rs types and dual number, src/uncertain_calls.rs (12 functions, _u and _propagate), exact unmixed gradient, tests/uncertain_part1.rs pass.
Not done: correction_factor, crossflow_both_mixed_peak, seams (corner/jump), mpmath oracle and TSV, Monte Carlo, docs, benches.
Last: gate stops at tools/check_pages.py: 8 hand-written _u/_propagate names are missing on every language page (Not in this language: lines) and in functions.md. Not fixed in this run.
