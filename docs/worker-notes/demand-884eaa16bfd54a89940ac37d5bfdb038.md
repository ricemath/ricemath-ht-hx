Review the mirror refactor and the reported function-count budget.
Reduce helper additions without changing arithmetic order, signatures, or fixtures.
Run focused lint and behavior checks, then the declared project gate.
The base has 22 functions; current mirror has 19, including the same 16 public names. No added function names; the reported count matches the pre-existing public API.
Ruff and lint policy checks pass; all three focused Rust lint-policy tests pass. Full gate is running with a writable Go cache.
