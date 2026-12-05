Repair the MATLAB documentation row after the line-budget post-check.
Inspect the existing package builder and tests; retain behavior while removing duplication.
Run focused Octave tests and the declared project gate; report results.
Verified CodeGraph checkout; MATLAB files are not indexed. Existing package/tests total 243 lines; total row including docs is 487.
Focused documentation and isolated package tests passed before edits. Shortened document prose while preserving API table, commands and checked example.
Row reduced from 487 to 399 lines including README bullet; focused tests pass after edits. Full gate started.
Full gate reached Go lint but staticcheck could not write its default cache in the read-only home. Rerun with writable XDG cache under target.
Final documentation keeps all exports and required sections; row is 390 lines plus this short progress record. Writable-cache gate remains running.
Finished: row reduced 487 to 390 lines; focused Octave tests passed, full gate exited 0 with GATE GREEN using writable XDG cache. No git writes performed.
