Implement the three temperature helpers in src/lmtd.rs and their independent generated references.
Start with a focused failing Rust test, then implement the checks and composition.
Keep existing fixtures and shared modules unchanged; run the focused tests and project gate.
Initial focused test fails on the base: all three required functions are missing. Added composition and input checks; independent reference generation is next.
Implemented the three helpers and Rust replay/property tests. Generator uses 70-digit textbook relations, scipy roots and a numpy mirror for measured tolerances.
Focused replay exposed a too-small inverse tolerance in the first generated f32 draft. Updated the numpy inverse mirror to use each target precision and retained the inverse-method 256-epsilon floor; property round trips already pass.
Focused tests pass in 0.28 s after tightening the round-trip bound eightfold. Added generator cases for zero denominators, negative R and overflow; the gate found only character-pattern style issues, now fixed.
The complete gate reached GATE GREEN, including no_std host tests, rustdoc and thumbv7em-none-eabihf. Final regenerated references contain 480 values and 29 named-error rows per type; a final gate rerun checks these added boundaries.
The added overflow fixture used f64-sized inputs in both files, so f32 correctly rejected its input before subtraction. Corrected the generator to choose finite overflow inputs separately per type; rerunning focused tests and the gate.
Complete: final focused tests pass in 0.30 s, all 509 rows per precision pass, and the final tools/gate.sh run ends GATE GREEN. Implemented only the requested source, spec, generator and test/data files plus this required work record.
