This attempt fixes the reported 478-line change against the 400-line budget.
I will consolidate repeated Go tests while preserving the six-function port and numerical checks.
I will run the focused race tests and the declared project gate before finishing.
Consolidated replay and inverse validation tables; approximation fixtures retain the removed duplicate range checks.
The first consolidation retained 437 lines. Sharing ordered input-error checks and approximation setup removes more duplication.
Reduced the six Go files from 478 to 391 lines through shared replay/input checks and compact setup; focused race tests passed before the final cleanup.
Focused race tests passed all replays. The gate reached Go lint but staticcheck could not write its default cache; rerunning with temporary caches.
Complete: six Go files total 391 lines; focused race tests pass; full gate exits 0 with GATE GREEN using writable temporary linter caches.
