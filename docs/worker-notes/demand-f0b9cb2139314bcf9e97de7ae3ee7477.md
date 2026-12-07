# Worker notes HX-SVERIF-FIX-R3-2-SERIES-AND-CORRECTION
- Plan: rename InvalidInput argument to unit_effectiveness in src/shell_tube.rs and go/shell_tube.go (checkSeries name arg),
  update generator tools/oracle/gen_series_units.py and regenerate fixtures, make shell_tube_correction_factor return NoValue
  at P = shell_tube_max_p for N 2,3; un-ignore f2/f4 tests; update report; run gate.
- Rust/generator/fixtures/report already done by d59cbcb; edited go/shell_tube.go checkSeries name arg; next: go test + gate
- 2026-12-07T12:41:04Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: PLAN.md, README.md, docs/sverif/dod.md, docs/sverif/report.md, docs/worker-notes/demand-f0b9cb2139314bcf9e97de7ae3ee7477.md, go/shell_tube.go, src/correction.rs, src/crossflow_inverse.rs, src/crossflow_mixed.rs, src/crossflow_unmixed.rs, src/flow.rs, src/flow_inverse.rs.
- 2026-12-07T12:42:05Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: PLAN.md, README.md, docs/sverif/dod.md, docs/sverif/report.md, docs/worker-notes/demand-f0b9cb2139314bcf9e97de7ae3ee7477.md, go/shell_tube.go, src/correction.rs, src/crossflow_inverse.rs, src/crossflow_mixed.rs, src/crossflow_unmixed.rs, src/flow.rs, src/flow_inverse.rs.
