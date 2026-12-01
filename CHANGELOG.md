# Changelog

## Unreleased

- Repository seeded from the ricemath-fluid-compressible seed (gate, rules, licences).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error` with the input checks, `Arrangement`
  and `Rating`, and the crate-internal bracketing solver (no allocation).
- `counterflow_effectiveness`, `parallel_flow_effectiveness` and `phase_change_effectiveness`, with unit
  tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the other 19 functions; fixtures for all of them with an mpmath oracle, an
  independent mpmath route and numpy or scipy values; fixture and spec checks in the gate.
