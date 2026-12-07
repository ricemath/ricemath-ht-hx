# demand-338bc22f
- Plan: fix F2 (series argument name unit_effectiveness) and F4 (correction factor NoValue at P = max_p for N 2,3) in src/shell_tube.rs / src/correction.rs, un-ignore the two tests in tests/sverif.rs, update report, run gate.
- F4: added p >= shell_tube_max_p check (N>1) in shell_tube_correction_factor; un-ignored f4 test. F2 conflicts with fixture tests/data/series_units.tsv (out of scope).
- 2026-12-07T11:50:18Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-338bc22f654b41379b8aced18cfff2ea.md, src/correction.rs, tests/sverif.rs.
- 2026-12-07T11:51:18Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-338bc22f654b41379b8aced18cfff2ea.md, src/correction.rs, tests/sverif.rs.
- 2026-12-07T11:52:18Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-338bc22f654b41379b8aced18cfff2ea.md, src/correction.rs, tests/sverif.rs.
- 2026-12-07T11:53:19Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-338bc22f654b41379b8aced18cfff2ea.md, src/correction.rs, tests/sverif.rs.
- 2026-12-07T11:54:19Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-338bc22f654b41379b8aced18cfff2ea.md, src/correction.rs, tests/sverif.rs.
- Gate: GATE GREEN. Done: F4 fixed and report updated; F2 waits for the owner (NEEDS_OWNER.json).
