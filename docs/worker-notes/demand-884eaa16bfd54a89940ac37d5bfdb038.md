I will fix the mirror refactor post-check findings within the assigned checkout.
I will preserve arithmetic order and fixture behavior while correcting NumPy typing.
I will reduce added helper functions to the stated budget, then run focused checks and the gate.
Reproduced six Pyright errors at np.finfo(D); Ruff already passes. Consolidating four private wrappers/helpers to reduce function count while keeping formulas local and independent of the oracle.
Explicit dtype names resolve all Pyright errors; Ruff and lint-policy checks pass. Compared 3,915 fixture mirror evaluations against the dependency base: exact result types and bytes match in f32/f64. Refreshed source hashes using the generator maintenance command; full gate is running.
Full gate passed Rust, C, lint, docs, and fixture checks but Staticcheck could not write its default cache in the sandbox. Re-running with XDG_CACHE_HOME under /tmp; AST confirms four fewer function definitions (23 to 19).
Additional 130 window/correction edge cases match pre-fix result bits, including R=1 and adjacent values; unknown dispatch still raises KeyError. Public Rust/C/TypeScript API files are unchanged, and the mirror has no Ruff baseline entry or suppression.
Finished: full gate ends GATE GREEN with XDG_CACHE_HOME=/tmp/hx-mirror-cache. Ruff, Pyright, fixture integrity, lint policy, 3,915 bit-identical fixture evaluations, and 130 edge checks pass; four private helper definitions removed, no public API file changes.
