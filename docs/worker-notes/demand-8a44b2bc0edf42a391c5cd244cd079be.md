Task: document MATLAB/Octave bindings and add a tested Octave package builder.
Read project rules and existing bindings before editing the seven task paths.
Start with documentation/package tests, then implement and run focused Octave tests.
Run the project gate; leave git writes to the launcher.
Added failing documentation and isolated-package tests; missing docs/builder fail as expected. Next: implement builder and example.
Implemented example and staging builder. Package tests use a child Octave with temporary config to avoid touching user package lists.
- 2026-12-05T00:34:12Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-8a44b2bc0edf42a391c5cd244cd079be.md, matlab/examples/example.m, matlab/pkg/DESCRIPTION, matlab/pkg/build_pkg.m, matlab/tests/test_docs.m, matlab/tests/test_pkg.m.
Added complete API/build documentation and the single README bullet; focused tests now exercise package metadata and output mutation.
Focused tests pass. Added archive licence/export checks and rejection of checkout output before any directory creation; starting full gate.
Full gate progressing through Rust, C and language binding checks; MATLAB source/package additions total 243 lines, below the 400-line limit.
Reviewed scope against the checkout start: only seven requested paths plus the required worker note changed. README adds exactly one line.
Gate Rust/std/no_std tests, rustdoc, microcontroller builds and C checks passed; gate is now checking Go bindings.
Gate stopped at Go staticcheck: default cache is read-only. Retrying gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under /tmp; no source changes.
All implementation and tests are written. Gate retry uses temporary caches; no changes to protected paths or gate configuration.
Gate retry has reached Go lint with writable temporary caches; focused Octave docs/package checks and MISS_HIT checks remain green.
Temporary caches resolved the blocker: Go lint reports zero issues and race tests pass. Waiting for cross builds and remaining binding checks.
Cross builds passed; WebAssembly matched 10082 fixture rows and Python passed 222 tests. Gate continues through Perl and MATLAB.
DONE: full tools/gate.sh exited 0 with final line GATE GREEN using temporary XDG and golangci caches. Octave replay: 10082 rows, zero differences. Documentation/package tests and all lint checks passed; MATLAB native build/checkcode remain documented owner steps. Launcher handles commits.
