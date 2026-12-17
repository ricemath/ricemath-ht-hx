# X21: F factor for crossflow and other TEMA shells

Task HX-X21-F-FACTOR-FOR-CROSSFLOW-AND-O-RS. Result: nothing built. No code, test, fixture or spec changed.

## Search of src/

Searched `src/` for `crossflow`, `correction`, `tema`, `F factor`. Evidence: `src/correction.rs`, `spec/correction_any.yaml`, `tests/correction_any.rs`.

## Items

| Item | Status | Reason and evidence |
|---|---|---|
| F factor of crossflow, both unmixed, Cmax mixed, Cmin mixed | Already present | `correction_factor<T: Float>(arrangement: Arrangement, p: T, r: T) -> Result<T, Error>` in `src/correction.rs:272` (row CROSSFLOW-CORRECTION-FACTOR, validated by routes O, X, P in `tests/correction_any.rs`). It computes F = NTU_counterflow / NTU_arrangement. This corrects the X20 note, which said no crossflow F existed. |
| F factor of crossflow, both fluids mixed | Left out | `correction_factor` returns `InvalidInput "arrangement"`; its doc says no inverse exists in this release. |
| F factor of the 1-2 and N-shell exchanger | Already present | `shell_tube_correction_factor`, `shell_tube_max_p` in `src/correction.rs`. |
| TEMA E with odd tube passes, F, G, H, J, X shells | Left out | `PROVENANCE.md` lists no read source for these P-R relations (Shah and Sekulic was not read). AGENTS.md 1.3 forbids writing them from memory or from `ht` code, and section 4 forbids citing a locator that was not read. Owner decision needed: add a source row to `PROVENANCE.md`, then one row per shell type. |

## Notes for later tasks

Bindings in other languages expose only `correction_factor` and the shell-and-tube functions. No new public function exists.

C ABI and wasm/TypeScript part (HX-X21-F-FACTOR-FOR-CROSSFLOW-AND-O-C): nothing built here, because the list above has nothing built.

Python (ctypes and pyo3) part (HX-X21-F-FACTOR-FOR-CROSSFLOW-AND-O-PY): nothing built here, because the list above has nothing built.

Go part (HX-X21-F-FACTOR-FOR-CROSSFLOW-AND-O-GO): nothing built here, because the list above has nothing built.

Ada and Perl part (HX-X21-F-FACTOR-FOR-CROSSFLOW-AND-O-ADAPL): nothing built here, because the list above has nothing built.

MATLAB/Octave and Excel (Office.js and XLL) part (HX-X21-F-FACTOR-FOR-CROSSFLOW-AND-O-MLXL): nothing built here, because the list above has nothing built.
