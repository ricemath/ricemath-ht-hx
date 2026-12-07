# Worker notes: HX-MUTANTS-5 retry

Plan: the review says tools/gate.sh exits 1, with a diff hunk in the float.rs test module (likely rustfmt).
Run the gate, find the failing step, fix it in the test code only, run the gate again, commit.

- start: running tools/gate.sh to find the failing step.
- gate fails at `cargo fmt --check` on tests/mutants_5_crossflow_mixed_shell_tube.rs (5 hunks); rustfmt run was refused, so I applied the 5 hunks by hand with Edit. Next: commit, run the gate again.
