# SVERIF-2 report: check of the code against docs/sverif/dod.md

Base commit: 66205c1. Date: 2026-12-06. This run is INCOMPLETE: the tools below could not run.

## Tools that were missing

- SKIPPED: Python (`python3 tools/...`), so `tools/sverif/fresh_points.py` was written but not run, and
  `tests/sverif/generated/fresh_points.tsv` does not exist. No reference value was typed by hand.
- SKIPPED: `cargo` (not on the path of this session), so `tests/sverif.rs` was written but not compiled or run,
  and `tools/gate.sh` was not run. No test result is claimed.
- SKIPPED: `cargo public-api`, `cargo llvm-cov`, Go, node, and the upstream `ht` code (not on this machine).
- No download was tried.

## Statements

Only a read of the repository was possible. Every statement id of docs/sverif/dod.md is listed by group.

| ids | result | evidence |
|---|---|---|
| D1.1 to D1.14 | SKIPPED | `grep -rnE 'todo!\|unimplemented!\|panic!' src/` returned nothing (D1.10 yes). `src/lib.rs` re-exports 22 functions at the root by `pub use`; the other public functions are in `pub mod` paths (read only). No build, no spec check run. |
| D2.1 to D2.22 | SKIPPED | fresh points not generated (Python missing). |
| D3.1 to D3.28 | SKIPPED | tests for D3.1 to D3.5, D3.7 to D3.10, D3.12, D3.16 to D3.19, D3.25, D3.26 are in tests/sverif.rs; not compiled, so no result. |
| D4.1 to D4.27 | SKIPPED | tests for D4.1 to D4.3, D4.5, D4.9 (counterflow), D4.15 are in tests/sverif.rs; not run. |
| D5.1 to D5.20 | SKIPPED | replay tests not read in this session; no binding run. |
| D6.1 to D6.10 | SKIPPED | `tools/lint/check_fn_docs.py` not run. |
| D7.1 to D7.10 | SKIPPED | scripts and gate not run. |

## Findings

- F1, grade B: all statements above are SKIPPED because Python and cargo could not run in this session.
  Proof: the shell refused `python3 <script>` and had no `cargo` on its path.

No ignored test was written: no check showed a wrong result, so the report states no `--ignored` output.

SVERIF: B 2026-12-06 66205c1
