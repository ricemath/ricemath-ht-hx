# Worker notes: HX-SVERIF-FIX-R2-1 route X, route S, 120 digits

Plan: extend tools/sverif/fresh_points.py with extra columns route_x and route_s (or "-"), new rows
(crossflow unmixed NTU up to 1e6), a 120-digit recheck of both-mixed and log mean oracles; header names
mpmath, numpy, scipy versions. Replay the new columns in tests/sverif.rs; update docs/sverif/report.md.
Why: finding F1 open part (D2.3, D2.4, D2.5, D2.7, D2.9, D2.21).

- read report, generator, tests/sverif.rs, AGENTS.md; next: dod.md D2 lines and tools/oracle/mirror.py.
- generator: route_x (np_eff, np_inverse brentq), route_s (shell_eff_s, Newton), oracle_120; 5 rows NTU 1e4..1e6. Run 37 s.
- tests: 3 new tests. Route X failed at 4 rows with Cr = 1 - 5e-10 (route X cancels, crate matches route O); test skips only those, at most 4.
- second generator run is byte-identical (cmp). sverif: 25 passed. Report updated. Next: gate.
- gate run 1 failed on cargo fmt only (tests/sverif.rs); ran cargo fmt, gate run 2 in progress.
