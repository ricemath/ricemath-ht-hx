Plan: list C fns with _u/_propagate lacking plain Ada fn; add plain Ada wrappers; add Rust test + feature file (no pytest here).
turn ~8: found 17 missing names; reading Ada patterns (pure Ada generics)
turn ~14: decided: Ada plain ports via Interfaces.C import of rm_hx_* (C-linked), non-generic pkg; Rust test + feature file + checker --plain
turn ~16: switching to pure-Ada port (consistent w/ ada/ pattern; Solve generic exists)
turn ~19: wrote Rating.Ntu/Size_Ua
turn ~27: wrote Shell_Jx(F,J,X), both-mixed F, temperatures_at; next: ada test + rust test + checker --plain; J2 pending
turn ~31: all 17 fns written; writing ada/tests/plain_ports_tests.adb replaying tests/data/{shell_f_h,shell_j_x,both_mixed_f}.tsv
- 2026-12-25T12:12:43Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: ada/src/ricemath_correction.adb, ada/src/ricemath_correction.ads, ada/src/ricemath_rating.adb, ada/src/ricemath_rating.ads, ada/src/ricemath_shell_jx.adb, ada/src/ricemath_shell_jx.ads, ada/tests/plain_ports_tests.adb, ada/tests/plain_ports_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-ed54bed5743a4d08afc518daa97c04e2.md, tools/check_ada_uncertainty.py.
- 2026-12-25T12:13:44Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: ada/src/ricemath_correction.adb, ada/src/ricemath_correction.ads, ada/src/ricemath_rating.adb, ada/src/ricemath_rating.ads, ada/src/ricemath_shell_jx.adb, ada/src/ricemath_shell_jx.ads, ada/tests/plain_ports_tests.adb, ada/tests/plain_ports_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-ed54bed5743a4d08afc518daa97c04e2.md, tools/check_ada_uncertainty.py.
turn ~38: building ada tests (slow); writing tests/ada_plain_ports.rs + feature file
- 2026-12-25T12:15:14Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: ada/src/ricemath_correction.adb, ada/src/ricemath_correction.ads, ada/src/ricemath_rating.adb, ada/src/ricemath_rating.ads, ada/src/ricemath_shell_jx.adb, ada/src/ricemath_shell_jx.ads, ada/tests/plain_ports_tests.adb, ada/tests/plain_ports_tests.ads, ada/tests/test_runner.adb, docs/worker-notes/demand-ed54bed5743a4d08afc518daa97c04e2.md, tests/ada_plain_ports.rs, tests/features/ada_plain_ports.feature.
final: all 17 ports done, Ada tests 10/10 OK, Rust tests pass; full gate not run
