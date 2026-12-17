# X19: shell-side rating (Bell-Delaware)

Status on 2026-12-15: **left out**. No code was added. No function was built.

## Search result

- `src/` has no function for shell-side rating, Bell-Delaware, ideal tube-bank j or f factors, or
  shell-side film coefficients (search for `bell`, `delaware`, `shell-side`, `shell_side` in `src/`).
  `src/shell_tube.rs` and `src/correction.rs` hold only the F correction and the effectiveness relations.
- `PLAN.md` line 49 lists "shell-side rating (Bell-Delaware and similar)" under "Later, not in 0.1".

## Function list

| Function | Status | Reason |
|---|---|---|
| `shell_side_coefficient` (Bell-Delaware, name suffix `_bd`) | left out | See below. |
| Ideal tube-bank j and f correlations (by layout angle, Re range) | left out | See below. |
| Correction factors Jc, Jl, Jb, Js, Jr (window, leakage, bypass, spacing, laminar) | left out | See below. |
| Shell-side pressure drop (Bell-Delaware) | left out | See below. |
| Second method (for example Kern, `_kern`) | left out | Not requested as a decision; same data question for its factors. |

## Reasons

1. **Recorded decision.** `docs/sverif/expansion.md` row S5 says "Shell-side rating excluded: still holds",
   and marks the source as "B: unread book; correlations, diagrams and any tabulated data each need terms
   review". It asks to "resolve geometry/data rights and split Bell-Delaware work into bounded rows" first.
2. **Data rights.** The Bell-Delaware method rests on tabulated correlation coefficients for the ideal tube
   bank (by tube layout and Reynolds range) and on empirical constants for the J factors. The licence of
   these tables in the published books is not clear, and `AGENTS.md` section 1 forbids a data table whose
   licence is not clear.
3. **Sources not read.** `PROVENANCE.md` lists no text source for this method. `AGENTS.md` section 4
   forbids a locator or equation number that was not read, and the `ht` Python package may not be written
   from memory (section 1.3). This run is offline, so no paper could be read.
4. **Fixtures.** Fixtures come only from `tools/oracle` generators, and a row may not change `tools/`
   (`AGENTS.md` section 2). No independent reference route (mpmath or a published table) exists for this
   method in the oracle.
5. **Size.** The method is more than one row (`AGENTS.md` section 3: at most 800 lines, 3 new files).

## What the owner must decide first

- Add a source row to `PROVENANCE.md` for the paper or standard to use, after a licence check.
- Decide whether the coefficient tables may be included, or only closed-form correlations.
- Add oracle routes to `tools/oracle` (a separate row), then split the work into bounded rows
  (ideal bank, J factors, pressure drop).

## C ABI and wasm/TypeScript

Status on 2026-12-15: nothing is built for X19, so `capi/` and `wasm/` have no X19 export; none was added.

## Python (ctypes and pyo3)

Status on 2026-12-15: nothing is built for X19, so the Python part has no X19 binding; none was added.

## Ada and Perl

Status on 2026-12-16: nothing is built for X19, so the Ada and Perl parts have no X19 port or binding; none was added.

## Go (go/)

Status on 2026-12-16: nothing is built for X19, so the Go part (`go/`) has no X19 function; none was added.

## MATLAB/Octave and Excel (Office.js and XLL)

Status on 2026-12-16: nothing is built for X19, so the MATLAB/Octave part (`matlab/`) and the Excel parts (`excel/`, `excel-xll/`) have no X19 function; none was added.
