# Worker notes demand-ac76b557
Plan: fix F2 (series_* InvalidInput names unit_effectiveness) and F4 (correction factor at P = max_p gives NoValue).
Change generator tools/oracle/gen_series_units.py, regenerate fixtures, rename in src/shell_tube.rs,
fix src/correction.rs bound check, un-ignore tests in tests/sverif.rs, run gate.
- F4 code already in correction.rs (merged cc32b4f); checking tests
- renamed, regenerated fixtures (mpmath 1.3.0 locally), un-ignored f2; running tests
- report updated; running gate
- gate failed on D3 table names; fixed table, rerunning gate
