Implement the twelve assigned modules' generated number forms and complete their form lists.
Read the existing functions before choosing exact formulas and executable examples.
Adjust only readers that must exclude generated forms, and preserve existing APIs and fixtures.
Run focused Rust tests and the relevant gate lint commands; the factory owns the full gate run.

Completed the four missing examples and selected the constant shell F correction factor as exact; other results require transcendental math or structured outputs. Added root ratio exports and excluded generated files from recursive documentation readers.

Initial generated tests exposed an unresolved Arrangement import in the LMTD wrappers. Disabled only mean_temperature_difference_ratio and ua_from_temperatures_ratio with explicit reasons, as the task requires; the generator and plain functions stay unchanged.

48 generated tests pass, and workspace clippy with warnings denied passes. Running module fixture/property tests, plain-API pins, documentation checks, and the remaining focused lint commands.

Module fixture/property tests and plain_signatures_and_results_are_pinned all passed; generator, fixture manifest, bibliography, spec/page/language coverage, Ruff, and lint-policy checks passed. Added a regression test proving only generated paths inherit documentation, while handwritten ratio functions still fail missing-doc checks.

Final checks: all 48 generated tests also pass in no_std mode; API/spec and documentation source tests pass. Corrected a needless raw-string hash found by final Clippy, and reran Clippy and the changed documentation tests. The full gate remains for the factory as instructed.

Finished: 12 completed lists and 48 generated wrappers/tests, native f32 retained, 34 root ratio exports, two documented disabled LMTD ratio forms. All focused tests and required Rust/Python lint commands pass. Source comparison confirms plain module bodies and protected inputs are unchanged; TSV trailing empty fields are the generator format. Full gate deferred to factory.

Handoff: final source diff confirms only the five generated-link lines were added to each assigned plain module, with no deletions. Protected generator, dependency files, fixtures, shared helpers and aggregate list have no diff from the authorized base.
