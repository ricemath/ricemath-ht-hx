Document the four public rating and shell-and-tube functions using repository specs and implementation.
Keep summaries, signatures, behavior, tests, and fixtures unchanged.
Add concise usage, errors, runnable examples, and related-function links.
Validate doctests, documentation links, and the declared project gate.
- 2026-12-01T16:37:29Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-f14b426e39bf4b63abc5dcba9b3d2393.md.
Read the plan, specs, shared errors, and exports; added all four doc sections with root imports and explicit input/error rules. Next run focused doctests and the gate.
Preserved existing formula explanations before Usage so each Usage section stays within eight lines; focused doctests are running.
All 24 focused doctests passed; gate formatting, lint, standard-mode tests, fixtures, and report checks passed. Verified executable code unchanged and all Usage sections at most eight lines; waiting for no_std and rustdoc checks.
Complete: tools/gate.sh ended GATE GREEN, including standard/no_std tests, 24 doctests, rustdoc with warnings denied, and the microcontroller build. Only function rustdoc and this required work record changed.
