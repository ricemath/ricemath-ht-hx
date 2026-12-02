This attempt addresses the reported generator lint and function-budget findings.
I will inspect the existing generator and reuse its oracle helpers where appropriate.
I will keep changes within the authorized generator and this required notes file.
Validation will include the focused Rust tests, generator checks, and project gate.
Reproduced pyright and refurb findings; reduced generator helpers from four to two and matched existing optional-import annotations.
Focused Rust tests pass (3 tests). Ruff caught closure binding and merged-helper complexity; fixed both without changing reference definitions.
