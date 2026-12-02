Port the six crossflow and flow inverse functions into the Go package.
Write fixture replay and Rust-equivalent tests first, then preserve Rust validation and operation order.
Keep changes within the six named Go files, plus this required worker note.
Run focused race tests and the project gate; leave commits to the launcher.
Read Rust implementations and tests; CodeGraph has no matching source symbols. Existing replay helper checks O/X/P and error names. Writing table-driven tests before implementation.
Added replay, validation-order, limits, series-window, inverse round-trip, and approximation tests. Started the expected failing Go build before adding functions; flow forward round-trip ports await their own forward-function row.
The tests failed on missing public functions as expected. Implemented all six with Rust operation order and existing typed errors; focused race replay and property tests are running.
Focused race tests are compiling; full gate has passed fixture integrity, specs, Rust docs, format, clippy, and baseline lint checks. Implementation and tests total 423 Go lines, within the 800-line row allowance.
