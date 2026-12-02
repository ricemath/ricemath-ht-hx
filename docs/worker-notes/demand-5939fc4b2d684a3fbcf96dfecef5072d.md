This attempt addresses the reported generator lint and function-budget findings.
I will inspect the existing generator and reuse its oracle helpers where appropriate.
I will keep changes within the authorized generator and this required notes file.
Validation will include the focused Rust tests, generator checks, and project gate.
Reproduced pyright and refurb findings; reduced generator helpers from four to two and matched existing optional-import annotations.
Focused Rust tests pass (3 tests). Ruff caught closure binding and merged-helper complexity; fixed both without changing reference definitions.
Pyright, refurb, and Ruff pass. Both f64 and f32 generated outputs match the checked-in data byte for byte; full gate is running.
Finished: generator helpers reduced from four to two; all reported lint findings are fixed. Pyright, refurb, Ruff, exact f64/f32 regeneration checks, focused Rust tests, and full tools/gate.sh pass; gate ends GATE GREEN.
