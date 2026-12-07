# demand-338bc22f
- Plan: fix F2 (series argument name unit_effectiveness) and F4 (correction factor NoValue at P = max_p for N 2,3) in src/shell_tube.rs / src/correction.rs, un-ignore the two tests in tests/sverif.rs, update report, run gate.
- F4: added p >= shell_tube_max_p check (N>1) in shell_tube_correction_factor; un-ignored f4 test. F2 conflicts with fixture tests/data/series_units.tsv (out of scope).
