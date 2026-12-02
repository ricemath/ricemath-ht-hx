Implement the three temperature helpers in src/lmtd.rs and their independent generated references.
Start with a focused failing Rust test, then implement the checks and composition.
Keep existing fixtures and shared modules unchanged; run the focused tests and project gate.
Initial focused test fails on the base: all three required functions are missing. Added composition and input checks; independent reference generation is next.
Implemented the three helpers and Rust replay/property tests. Generator uses 70-digit textbook relations, scipy roots and a numpy mirror for measured tolerances.
Focused replay exposed a too-small inverse tolerance in the first generated f32 draft. Updated the numpy inverse mirror to use each target precision and retained the inverse-method 256-epsilon floor; property round trips already pass.
