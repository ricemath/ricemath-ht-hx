# X20: fouling resistance tables and the F factor of other TEMA shells

Task HX-X20-FOULING-RESISTANCE-TABLES-RS. Result: nothing built. Every function named in the
task text is either already present or left out with a reason. No code, test, fixture or spec
was changed.

## Search of src/ (identifiers from the task text and PLAN.md line 50)

Search for `fouling`, `foul`, `TEMA` and `tema` in `src/` (case-insensitive, by ripgrep and grep).
No hit for fouling. The only TEMA-related text in `src/` is the doc of `src/correction.rs` (lines 1 to 20),
which describes the N-shell, 1-2 exchanger `F` factor (`shell_tube_correction_factor`, `shell_tube_max_p`,
`correction_factor`). That is the shell-and-tube `F` already present; it is not a new TEMA variant.

## Items

| Item named in the task | Status | Reason and evidence |
|---|---|---|
| Fouling resistance tables (databases), e.g. `fouling_resistance(service)` | Left out | PLAN.md line 50 lists them under "Later, not in 0.1". `docs/sverif/expansion.md` line 27 says no fouling table entries are supplied, and line 64 (S7) says the owner must approve dataset terms and engineering-data ownership before any table is copied or a lookup API is specified. AGENTS.md section 1 and PLAN.md (PROVENANCE.md) have no licensed source for fouling data. The task rule "add no data table whose licence is not clear" forbids copying one. |
| `F` factor of crossflow (crossflow LMTD correction) | Left out | Only the crossflow effectiveness and NTU functions exist (`crossflow_unmixed_effectiveness`, `crossflow_mixed.rs` and `crossflow_inverse.rs`). A crossflow `F` correction function is not in `src/`. PLAN.md line 50 lists it under "Later". No read source for its formulas exists in PROVENANCE.md (Shah and Sekulic was not read), so writing it from memory is forbidden by AGENTS.md section 1.3. |
| `F` factor of TEMA E with odd tube passes | Left out | PLAN.md line 50 "Later". No source read; AGENTS.md section 1.3 forbids writing it from memory. |
| `F` factor of TEMA F, G, H, J, X shells | Left out | PLAN.md line 50 "Later". No source read; same reason as above. |
| `F` factor of the 1-2 shell and N-shell (`shell_tube_correction_factor`, `shell_tube_max_p`, `correction_factor`) | Already present | `src/correction.rs` lines 135, 212, 272. Not new. |

## Notes for later tasks (other languages)

- No public function for fouling resistance or for the crossflow or TEMA `F` factors exists in the Rust
  crate after this task. Bindings in other languages should not expose them yet.
- To build any of the left-out items, the owner first has to approve a data-licence entry in
  `PROVENANCE.md` and a source row (AGENTS.md section 1.1), and a source must be read and cited with a
  locator that was actually read (AGENTS.md section 4).
- Owner decision needed (not made here): whether the fouling tables and the TEMA `F` factors
  are to be added in a later release, and which source and licence to use.

## Gate

`tools/gate.sh` was run on this head; see the result line in the final message of the run.

Task HX-X20-FOULING-RESISTANCE-TABLES-C (C and wasm/TypeScript part): nothing built, so no C ABI (capi/) or wasm/TypeScript export was added for fouling resistance tables or the TEMA F factors.

C and wasm/TypeScript part (HX-X20-FOULING-RESISTANCE-TABLES-C): nothing listed as built above, so no C ABI (capi/) or wasm/TypeScript export was added.

Python part (HX-X20-FOULING-RESISTANCE-TABLES-PY): nothing listed as built above, so no ctypes or pyo3 binding was added for fouling resistance tables or the TEMA F factors.

Go part (HX-X20-FOULING-RESISTANCE-TABLES-GO): nothing listed as built above, so no Go function was added to go/.

Ada and Perl part (HX-X20-FOULING-RESISTANCE-TABLES-ADAPL): nothing listed as built above, so no native Ada port (ada/) or Perl binding (perl/) was added for fouling resistance tables or the TEMA F factors.

MATLAB/Octave and Excel part (HX-X20-FOULING-RESISTANCE-TABLES-MLXL): nothing listed as built above, so no MATLAB/Octave function (matlab/) and no Excel Office.js or XLL function (excel/, excel-xll/) was added for fouling resistance tables or the TEMA F factors.
