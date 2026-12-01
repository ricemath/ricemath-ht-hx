# HX-RELEASE-0-1-DRY-RUN

Prepare release 0.1 docs and version 0.1.0 without publishing. The owner publishes later; `publish = false` stays.

File set only: README.md, CHANGELOG.md, PLAN.md, Cargo.toml, Cargo.lock, CITATION.cff, docs/release-checklist-0.1.md. No change under src/, tests/, tools/, spec/, or examples/.

README table: 22 public functions from spec summary and range_note, plus largest route O errors from docs/validation-report.json. Checklist lists cargo package files and open PLAN.md points. Then run tools/gate.sh.

Next: read README, CHANGELOG, Cargo.toml, CITATION.cff, validation-report.json, and spec summaries.
