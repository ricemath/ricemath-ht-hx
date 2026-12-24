# Worker notes: demand-8ade08dc1eb5444f81bceed49c9049b2

- Plan: .git-msg files were already removed at HEAD; fix the perlcritic findings in HtHx.pm and 30-uncertain.t.
- Done: split HtHx.pm into _make_wrapper/_plain_result/_install_function, hash arg for _uncertain_call, /x regex; test uses can() and read_lines, ends with 1;. perlcritic clean on all perl files; prove on 30-uncertain, 01-smoke, 02, 03, 20, 22-pod, 00 passes.

- 2026-12-24T10:10:23Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: perl/lib/Math/RiceMath/HtHx.pm, perl/t/30-uncertain.t.
