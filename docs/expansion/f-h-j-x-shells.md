# F, H, J and X shells (HX-F-FACTOR-F-H-J-X-RS)

Result: F, J (one tube pass) and X built in the `P`-`NTU` form; H and J with two tube passes left out.
Convention: the shell fluid is side 1, `ntu1 = UA / Cs`, `r = Cs / Ct`, `P = (Ts_in - Ts_out) / (Ts_in - Tt_in)`.
Citation of every item: derived from the differential energy balances; `read: none`, `locator: missing`; method name: energy-balance derivation. No fitted constant.

## New signatures (for later tasks in other languages)

```text
// src/shell_f_h.rs, spec/shell_f_h.yaml
pub fn shell_f_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
pub fn shell_f_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
pub fn shell_f_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
// src/shell_j_x.rs, spec/shell_j_x.yaml
pub fn shell_j_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
pub fn shell_j_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
pub fn shell_j_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
pub fn shell_x_p<T: Float>(ntu1: T, r: T) -> Result<T, Error>
pub fn shell_x_ntu1<T: Float>(p: T, r: T) -> Result<T, Error>
pub fn shell_x_correction_factor<T: Float>(p: T, r: T) -> Result<T, Error>
```

All are re-exported at the crate root. Errors: `InvalidInput` with name `ntu1`, `p` or `r`; `NoValue` at or above the largest `P`.

## Items

| Item | Status | Reason |
|---|---|---|
| F shell, two tube passes | Built | With the tube fluid meeting the second shell pass first, each pass is in counterflow and the F shell equals one counterflow exchanger (derivation in the module doc), so `F = 1`. Checked by integrating the coupled balances of both halves. |
| F shell, four tube passes | Already present | Equals `shell_tube_effectiveness(ntu, cr, 2)`. |
| F shell, same-order arrangements | Left out | They have a temperature cross and a `P` that falls after a peak, so no unique inverse. |
| J shell, one tube pass, shell inlet at the middle | Built | Counterflow half and parallel-flow half; closed form in the module doc; reference by integrating both halves. |
| J shell, one tube pass, shell inlets at the ends | Left out | A different arrangement; not asked for in this task text, one more half-model needed. |
| J shell, two tube passes | Left out | The shell stream exchanges with two tube passes at once in each half: a coupled three-stream system with the tube loop through both halves. It does not fit in this run; it needs its own row. |
| H shell | Left out | Needs a fixed flow-split and tube-pass convention (an owner decision) and the same coupled system as J with two tube passes. |
| X shell, shell fluid unmixed | Built | Equals `crossflow_unmixed_effectiveness` and `crossflow_unmixed_ntu` (tube fluid unmixed in separate tubes); for `r > 1`, `P = eps(ntu1 r, 1/r) / r`. |

## Reference values

`tools/oracle/gen_shell_f_h.py` and `gen_shell_j_x.py` (mpmath, 40 digits). F and J: the balances are solved with the matrix exponential of the linear system. X: the crossflow partial differential equation has no ODE form; its reference is the exact gamma series (the method of the present crossflow generator). No crate code is shared.
`docs/validation-report.json` is not changed: it lists the fixture files of the older rows and is made by another tool.
