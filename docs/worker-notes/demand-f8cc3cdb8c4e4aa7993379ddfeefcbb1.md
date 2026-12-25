Plan: list C header _u/_propagate fns, diff vs go/, add missing in Go, coverage test in gate.
Found 13 missing: crossflow_both_mixed_correction_factor + shell_{f,j,x,j2}_{p,ntu1,correction_factor}; no Go plain call exists. Port plain+U+Propagate; coverage test vs C header; fix gen_uncertainty_scope.py.
- 2026-12-25T06:02:09Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-f8cc3cdb8c4e4aa7993379ddfeefcbb1.md, go/crossflow_both_mixed_f.go.
plain shell_f_h.go shell_j_x.go written, building. next: uncertain_shell_fjx.go
uncertain_shell_fjx.go written. next: ref test, scope generator, coverage test, docs
