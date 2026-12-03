Implement Python fixture replay tests and reusable decoding/comparison helpers.
Inspect the Rust emitter and JavaScript replay to preserve argument and detail semantics.
Validate missing-input failure, all fixture rows, lint, and the project gate.
Keep changes within the named test and authorized gate fixes; leave fixtures unchanged.
Inspection found all 37 Rust/C functions, but Python exposes only 33; implement strict replay before deciding the scope blocker.
Added strict 37-function replay and reusable helpers, including framing and missing-environment tests; ruff passes. Focused pytest and gate are running.
Focused Python suite: 209 passed, 2 failed in 1.65 s; 10,082 rows examined, 882 fail only on four absent Python bindings and their f32 twins. Missing-variable run fails with the named variable as required.
Recorded owner question with prerequisite-task recommendation: protected Python binding files are the only missing fix. All 9,200 rows for existing bindings match; missing functions account for all 882 failures. Gate passed workspace tests and is checking no_std.
Gate passed Rust workspace/no_std tests, rustdoc, generated C header and 444 C smoke checks; waiting for binding stages before finalizing the blocked result.
Gate stopped at Go staticcheck because its default cache is read-only. Retrying the unchanged gate with XDG_CACHE_HOME in /tmp; Python replay remains blocked only by unauthorized missing bindings.
Cache-directed gate rerun again passed Rust and C checks and reached Go staticcheck; no source changes beyond the replay test, notes and required owner-question artifact.
- 2026-12-03T14:30:45Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-68e4d5e0105f44dea61e7ddfa7a6dfb3.md, python/tests/test_replay.py.
Gate Go lint, race tests and benchmark smoke passed with the writable cache; Go cross-build checks now run before Python.
Go cross builds passed; WebAssembly built and checked all 37 function types. Waiting for Node replay and the gate Python stage.
Final: gate reached Python after all Rust/C/Go/Wasm stages passed (Wasm replay: 10,082 equal-bit rows). Python: 209 passed, 2 failed in 1.75 s; all 882 failures are the eight absent bindings. Ruff and format pass. NEEDS_OWNER.json requests a separate prerequisite task because binding edits are outside this immutable tests-only packet. RESULT PARTIAL pending those bindings and a green gate.
