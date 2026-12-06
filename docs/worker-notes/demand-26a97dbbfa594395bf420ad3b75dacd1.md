This documentation task will scope expansion candidates from the repository plan, provenance and existing public API.
Draft specifications will remain under docs/sverif/proposed/; no implementation or fixture changes are planned.
Source and licence gaps will be recorded explicitly without fetching outside material.
Validation will check the document shape and run the project gate with local temporary and cache folders.
- 2026-12-06T21:34:39Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-26a97dbbfa594395bf420ad3b75dacd1.md.
Read the plan, provenance, done bar and representative specs; existing module APIs exceed the root re-exports and several older scope exclusions. Next: draft new convenience forms and explicitly defer source-dependent correlations.
Wrote 14 candidates and four draft specs, avoiding functions already implemented. External inventory and direct textbook checks are marked skipped because network and unapproved sources are unavailable; next validate shape and run the gate.
The initial inline Node check counted a prose “when” outside validation and failed; restricted it to validation clauses and all shape checks pass (14 candidates, four drafts, 250 documentation lines). The required gate is running. The separately mandated worker note is the sole exception to the docs/sverif-only file set.
The gate has passed the default Rust tests and fixture replays and is testing no_std. Tightened the proposed normalization overflow contract to a deterministic NoValue for overflowing mapped NTU; no source, fixture or implementation file changed.
Checked the full diff against the starting base: five expansion documents plus the explicitly required worker note, with no implementation changes or whitespace errors. Rust default/no_std/doc tests and C smoke/build checks have passed; the gate is checking Go tooling.
Go static analysis reports zero issues; pure Go and cgo race tests and single-run benchmarks pass. The unchanged project gate is continuing through its cross-platform and remaining binding checks.
No document changes remain. The gate is still compiling Go cross targets; no failure has been reported. Waiting for the full gate result before handoff.
Go cross builds and WebAssembly checks passed, including 10,082 fixture rows with equal native/wasm bits. The gate has advanced through Excel checks and continues to the remaining bindings; documentation validation remains green.
The gate stopped in Wine at Excel XLL validation because its server directory under the runtime filesystem is read-only. Retrying the unchanged gate with XDG_RUNTIME_DIR in a local target folder, alongside the required temporary/cache folders.
The retry uses only a process-local runtime-directory override, with no gate or service changes. Cached builds are progressing through the same checks; all reported checks still pass before the Wine retry.
