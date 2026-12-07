# Worker notes HX-SVERIF-FIX-R3-2-SERIES-AND-CORRECTION
- Plan: rename InvalidInput argument to unit_effectiveness in src/shell_tube.rs and go/shell_tube.go (checkSeries name arg),
  update generator tools/oracle/gen_series_units.py and regenerate fixtures, make shell_tube_correction_factor return NoValue
  at P = shell_tube_max_p for N 2,3; un-ignore f2/f4 tests; update report; run gate.
- Rust/generator/fixtures/report already done by d59cbcb; edited go/shell_tube.go checkSeries name arg; next: go test + gate
