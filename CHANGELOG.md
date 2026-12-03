# Changelog

## Unreleased

- Private Python package `ricemath_ht_hx` using ctypes, f64 and f32 calls, thread replay and checked example in `docs/python.md` (not published, no wheel).
- Private WebAssembly module and JavaScript wrapper, f64 and f32 calls, Node example and gate-checked documentation in `docs/wasm.md` (not published).
- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_hx.h`, every function in f64 and f32, not published).

## 0.1.0 (not yet published)

Not yet published. The crate keeps `publish = false`. The owner does the first publish.

- Shared API: the sealed `Float` trait (`f32` and `f64`, through `libm`), `Error` with the input checks, `Arrangement` and `Rating`, and the crate-internal bracketing solver (no allocation).
- The 22 public functions of release 0.1, re-exported at the crate root:
  - `shell_tube_correction_factor`, `shell_tube_max_p`
  - `crossflow_unmixed_ntu`
  - `crossflow_cmax_mixed_effectiveness`, `crossflow_cmin_mixed_effectiveness`, `crossflow_both_mixed_effectiveness`, `crossflow_cmax_mixed_ntu`, `crossflow_cmin_mixed_ntu`
  - `crossflow_unmixed_effectiveness`
  - `counterflow_effectiveness`, `parallel_flow_effectiveness`, `phase_change_effectiveness`
  - `counterflow_ntu`, `parallel_flow_ntu`, `phase_change_ntu`
  - `log_mean_temperature_difference`, `counterflow_lmtd`, `parallel_flow_lmtd`
  - `effectiveness`, `rate`
  - `shell_tube_effectiveness`, `shell_tube_ntu`
- `docs/validation-report.json`: one row per function and float type. The `worst` field is the largest route O error, in units of `eps * scale`. The gate compares a fresh run of `examples/validation_report.rs` with that file.
- Oracle fixtures for every function (mpmath routes O and S, numpy or scipy route X) and the gate (`tools/gate.sh`).
