# Worker notes demand-914c506d03214de5a1fd5b1c88abafc0
- Goal: add correction_factor (crossflow/parallel/counterflow/shell-tube) in src/correction.rs, tests/correction_any.rs, spec, generator, data.
- Review failed: gate fails on spec/correction_any.yaml missing keys name,row; fixture file missing; correction_factor in no spec.
- Plan: read AGENTS.md, tools/gate.sh, src/correction.rs, existing spec format; implement minimal.
- 2026-12-01T17:43:18Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: Cargo.toml, README.md, docs/metadata.toml, docs/worker-notes/demand-914c506d03214de5a1fd5b1c88abafc0.md, spec/sizing.yaml, src/correction.rs, src/crossflow_inverse.rs, src/crossflow_mixed.rs, src/crossflow_unmixed.rs, src/flow.rs, src/flow_inverse.rs, src/lmtd.rs.
- Turn ~5: generator running in background (slow mpmath). Spec + src fn exist; missing only data tsv.
- 2026-12-01T17:45:19Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: Cargo.toml, README.md, docs/metadata.toml, docs/worker-notes/demand-914c506d03214de5a1fd5b1c88abafc0.md, spec/sizing.yaml, src/correction.rs, src/crossflow_inverse.rs, src/crossflow_mixed.rs, src/crossflow_unmixed.rs, src/flow.rs, src/flow_inverse.rs, src/lmtd.rs.
- 2026-12-01T17:46:21Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: Cargo.toml, README.md, docs/metadata.toml, docs/worker-notes/demand-914c506d03214de5a1fd5b1c88abafc0.md, spec/sizing.yaml, src/correction.rs, src/crossflow_inverse.rs, src/crossflow_mixed.rs, src/crossflow_unmixed.rs, src/flow.rs, src/flow_inverse.rs, src/lmtd.rs.
