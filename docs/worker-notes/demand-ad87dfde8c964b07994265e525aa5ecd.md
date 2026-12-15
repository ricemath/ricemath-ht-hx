Port the shell-and-tube public API to the existing generic Ada library.
Read the Rust definition, shared Ada helpers, fixture replay, and Go port.
Write failing Ada tests first, then implement within the row size limit.
Run focused Ada checks and the project gate; record any limitations here.
- 2026-12-15T08:56:00Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-ad87dfde8c964b07994265e525aa5ecd.md.
Tests now cover six public functions, both fixture formats, identities and input order; first build must fail before the package exists.
The missing-package build failed as intended. All six APIs are implemented with shared input/value helpers, u32-sized counts, and explicit overflow handling; compiling focused AUnit tests next.
Focused compilation is still running without diagnostics. Formatting only the new library package; retaining the existing compact test style to stay within 400 added lines.
The compiler found required forward declarations for private helper bodies; added them and restarted the focused build. New package formatting passes.
Focused build now passes warnings-as-errors and formatting. Running AUnit for both precisions; separate suite registration makes shell/series coverage visible in gate output.
Both-precision fixture and property tests pass. Added full-u32-count endpoint checks and the Rust Cr=1 supremum identity; full gate is running.
Refactored test groups into short subprograms to meet the 80-line limit. Full gate has passed fixture integrity, specs, Rust clippy and C lint; remaining stages continue.
The final edge-case build is in progress while the full gate compiles its Rust tests; no new failures have appeared.
All six AUnit cases pass, including the new shell/series case and full-count endpoints. Rust tests are green; the gate continues through SIMD and other language checks.
- 2026-12-15T09:02:05Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: ada/src/ricemath_shell_tube.adb, ada/src/ricemath_shell_tube.ads, ada/tests/shell_tube_tests.adb, ada/tests/test_runner.adb, docs/worker-notes/demand-ad87dfde8c964b07994265e525aa5ecd.md.
Final Ada rerun passes all six cases. Full gate continues successfully through SIMD Rust tests; waiting for the remaining configured checks.
Gate stopped at Go staticcheck because the default cache is read-only. Retrying with XDG_CACHE_HOME in writable /tmp; no repository configuration changes.
Writable-cache gate retry has passed the Rust and SIMD checks again; no code changes were needed after the successful Ada tests.
The cache retry resolved Go staticcheck: lint reports zero issues and race tests pass. Gate is now in cross-builds before Ada checks.
Gate Ada build and format pass; gnatcheck is unavailable and skipped by the gate. SPARK proof and remaining wrapper checks are running.
SPARK proves all 27 checks. Gate reached the AUnit run for Float and Long_Float; no code failures remain.
Gate AUnit passes all six cases; wasm replays 10082 rows with matching bits. Remaining checks are wrapper builds and examples.
Gate hit Wine's read-only runtime directory after Ada and wasm passed. Retrying with XDG_RUNTIME_DIR and XDG_CACHE_HOME under writable /tmp.
Kept the complete change below 400 added lines by compacting test loop endings; gate retry uses writable cache and runtime directories.
The final gate retry again passes Rust, C, and Go lint with both sandbox directory overrides; waiting for Ada and wrapper stages.
Final retry passes Ada build, format, and all 27 proof checks; AUnit is rebuilding after the test-only line compaction.
All Ada checks and the six AUnit cases pass again. Final retry reached Excel/Wine with writable runtime storage; wrapper checks remain.
Finished all six APIs and 3201 fixture rows in both precisions; AUnit and proof pass. Gate remains blocked by Excel Wine writing /run/user/1000, even with runtime override; no protected paths changed.
