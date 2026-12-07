# Worker notes: HX-SVERIF-FIX-R2-1 route X, route S, 120 digits

Plan: extend tools/sverif/fresh_points.py with extra columns route_x and route_s (or "-"), new rows
(crossflow unmixed NTU up to 1e6), a 120-digit recheck of both-mixed and log mean oracles; header names
mpmath, numpy, scipy versions. Replay the new columns in tests/sverif.rs; update docs/sverif/report.md.
Why: finding F1 open part (D2.3, D2.4, D2.5, D2.7, D2.9, D2.21).

- read report, generator, tests/sverif.rs, AGENTS.md; next: dod.md D2 lines and tools/oracle/mirror.py.
