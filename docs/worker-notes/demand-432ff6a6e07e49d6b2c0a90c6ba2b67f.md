Will inspect the plan, provenance, and named lint sites before changing code.
Will clear only remaining listed lint findings and adjust their baseline counts.
Will preserve arithmetic order, fixtures, and public signatures.
Will run focused lint checks and the project gate to verify behavior.
Initial clippy passed with suppressions; removing them reproduces dead-code findings across shared-helper consumers. Next replace report indexing/panics and exact-value comparisons, and exercise shared helpers directly.
