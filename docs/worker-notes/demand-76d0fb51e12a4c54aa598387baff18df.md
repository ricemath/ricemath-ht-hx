Port the six crossflow and flow inverse functions into the Go package.
Write fixture replay and Rust-equivalent tests first, then preserve Rust validation and operation order.
Keep changes within the six named Go files, plus this required worker note.
Run focused race tests and the project gate; leave commits to the launcher.
Read Rust implementations and tests; CodeGraph has no matching source symbols. Existing replay helper checks O/X/P and error names. Writing table-driven tests before implementation.
Added replay, validation-order, limits, series-window, inverse round-trip, and approximation tests. Started the expected failing Go build before adding functions; flow forward round-trip ports await their own forward-function row.
The tests failed on missing public functions as expected. Implemented all six with Rust operation order and existing typed errors; focused race replay and property tests are running.
Focused race tests are compiling; full gate has passed fixture integrity, specs, Rust docs, format, clippy, and baseline lint checks. Implementation and tests total 423 Go lines, within the 800-line row allowance.
Focused race tests passed: all 489 float64 and 464 float32 fixture rows, plus property, validation-order, window, and approximation checks. Deferred tests/flow_inverse.rs::forward_inverse_round_trips because its forward functions are not part of this row, as permitted by the packet.
Lint found gofumpt spacing in the three new test files; fixed it without baseline changes. Found generated approximation fixtures under tests/data, and will replay those too so all six functions have oracle coverage.
Added both generated approximation fixture replays, including oracle bounds, exact-series comparison, error kinds and names, and logged reports. Applied gofumpt; rerunning focused race tests after that addition.
All six functions now pass oracle replays, including 68 approximation rows per type. Gate reached Go staticcheck but its default cache is read-only; rerunning the unchanged gate with writable temporary lint caches.
Final scope check shows exactly the six requested Go files plus the mandatory worker note. Approximation replay now asserts exact row/error counts. No fixture, dependency, lint baseline, or existing Go file changed; waiting for the gate with temporary caches.
The unchanged gate is rerunning with writable lint caches; Rust, fixture, and C checks remain green so far. Final Go replay counts are fixed and all new tests complete well under one minute each.
Gate passed Rust tests in std and no_std, generated report comparison, C tests, microcontroller builds, Go build/vet and formatting. Waiting for Go lint, race suite, benchmarks and cross builds; no further code changes planned.
- 2026-12-02T19:04:14Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: docs/worker-notes/demand-76d0fb51e12a4c54aa598387baff18df.md, go/crossflow_inverse.go, go/crossflow_inverse_test.go, go/crossflow_unmixed.go, go/crossflow_unmixed_test.go, go/flow_inverse.go, go/flow_inverse_test.go.
Final verification: tools/gate.sh exited 0 with GATE GREEN; Go lint reported zero issues, full Go race tests and cross builds passed. Six functions and tests are complete; the permitted flow forward/inverse property port is deferred to its forward-function row. Work left on disk for launcher snapshots and commit.
