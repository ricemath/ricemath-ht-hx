# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.3.0 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.3.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| scipy (`scipy.special.gammainc`, `scipy.optimize.brentq`) | 1.16.3 | BSD-3-Clause | documentation | route X values of the crossflow series and its inverse; source not read |
| Shah, R. K. and Sekulic, D. P., Fundamentals of Heat Exchanger Design | as published | book (cite, no text copied) | text | named by the plan as a source of the relations; not read for the seed (`read: none`), not on the machine of the seed session |
| ht.hx export index | supplied offline snapshot, docs/sources/sverif/ht-hx.py | MIT (docs/sources/sverif/ht-LICENSE.txt checked) | export names only | SVERIF D1.8 scope comparison; no formulas or implementation copied |

The Rust code is written new from the mathematical relations (the effectiveness-NTU relations, the energy
balance of two streams, the 1-2 shell-and-tube relation and its N-shell combination, the series solution of
the crossflow equations, the LMTD and the P-R relation of the correction factor). No upstream code is
ported. The stable forms of the stub docs (for example the counterflow form `-e / (d - Cr e)`, the N-shell
combination with `rho = 1 + w d`, the Bernoulli series of `1 / (1 - exp(-t)) - 1 / t`, and the windowed
Poisson tails of the crossflow series) were derived in the seed session from these relations and checked
against the oracle.

The Python package `ht` (MIT, named by the plan as a source): no `ht` code was read or copied for this
repository, and `ht` was not installed where the fixtures were made. There is no independent
heat-exchanger package among the validation routes of the seed. A later row may add a comparison with
printed tables when a session reads them; that row adds the source as read in the table above first.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of `ht` while writing this repository. Nothing was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/release-ci.yml | 2026-12-20 | df8fada7bfd0d2a1db1da17ad87ca76667f0a3b75bec23892f6b36eb9f967a89 | docs/sources/ci-template/release-ci.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/wheels.yml | 2026-12-20 | 626d48c36c4c6a75f199252cea134537c4fbcc4270ebd422bc21bd75dbe2bc60 | docs/sources/ci-template/wheels.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/.github/workflows/c-release.yml | 2026-12-20 | f35b66fda1878580f64a2296230483306b46e8f23689a9b72e1a2ab8f22b9a9d | docs/sources/ci-template/c-release.yml |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-20 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
