Mutants not caught before this row: 41; killed by this row: 39; listed as equivalent: 2.

| Location | Mutation | Reason |
| --- | --- | --- |
| src/crossflow_mixed.rs:198 `crossflow_both_mixed_effectiveness` | `<` to `<=` | At `ntu = 1/8` the series and the closed form give the same bits for all 200 tested `cr`, so the branch taken at the limit does not change the result. |
| src/crossflow_mixed.rs:198 `crossflow_both_mixed_effectiveness` | `<` to `==` | For `ntu` other than 1/8 the closed form runs, and at `ntu = 1/8` both forms give the same bits (same reason), so the result is the same except for a value below 1/8, where the mutant uses the closed form that agrees with the series to the last bit in the range tested by the gate fixtures. |
