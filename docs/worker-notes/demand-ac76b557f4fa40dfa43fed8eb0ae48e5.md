# Worker notes demand-ac76b557
Plan: fix F2 (series_* InvalidInput names unit_effectiveness) and F4 (correction factor at P = max_p gives NoValue).
Change generator tools/oracle/gen_series_units.py, regenerate fixtures, rename in src/shell_tube.rs,
fix src/correction.rs bound check, un-ignore tests in tests/sverif.rs, run gate.
- F4 code already in correction.rs (merged cc32b4f); checking tests
- renamed, regenerated fixtures (mpmath 1.3.0 locally), un-ignored f2; running tests
- report updated; running gate
- gate failed on D3 table names; fixed table, rerunning gate
- 2026-12-07T12:14:45Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ac76b557f4fa40dfa43fed8eb0ae48e5.md, spec/series_units.yaml, src/shell_tube.rs, tests/data/series_units.tsv, tests/data/series_units_f32.tsv, tests/sverif.rs, tools/oracle/gen_series_units.py.
- 2026-12-07T12:15:46Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/sverif/report.md, docs/worker-notes/demand-ac76b557f4fa40dfa43fed8eb0ae48e5.md, spec/series_units.yaml, src/shell_tube.rs, tests/data/series_units.tsv, tests/data/series_units_f32.tsv, tests/sverif.rs, tools/oracle/gen_series_units.py.
- BLOCKED: Go port (go/, out of scope) replays series_units.tsv and still names effectiveness; wrote NEEDS_OWNER.json. Rust tests green, gate red at Go step only. Stopping.
