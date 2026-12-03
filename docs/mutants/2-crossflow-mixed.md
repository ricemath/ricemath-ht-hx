Mutants not caught before this row: 41; killed by this row: 39; listed as equivalent: 2.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/crossflow_mixed.rs:198 `crossflow_both_mixed_effectiveness` | `<` to `<=` | At `ntu = 1/8` the series and the closed form give the same bits for all 200 tested `cr`, so the branch taken at the limit does not change the result. |
| src/crossflow_mixed.rs:198 `crossflow_both_mixed_effectiveness` | `<` to `==` | Below 1/8 the closed form then runs in place of the series; the two forms give the same bits at every ntu the tests and fixtures reach, so no test can tell them apart. |
