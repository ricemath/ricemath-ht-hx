# Worker notes demand-914c506d03214de5a1fd5b1c88abafc0
- Goal: add correction_factor (crossflow/parallel/counterflow/shell-tube) in src/correction.rs, tests/correction_any.rs, spec, generator, data.
- Review failed: gate fails on spec/correction_any.yaml missing keys name,row; fixture file missing; correction_factor in no spec.
- Plan: read AGENTS.md, tools/gate.sh, src/correction.rs, existing spec format; implement minimal.
