Plan: list C fns with _u/_propagate lacking plain Ada fn; add plain Ada wrappers; add Rust test + feature file (no pytest here).
turn ~8: found 17 missing names; reading Ada patterns (pure Ada generics)
turn ~14: decided: Ada plain ports via Interfaces.C import of rm_hx_* (C-linked), non-generic pkg; Rust test + feature file + checker --plain
turn ~16: switching to pure-Ada port (consistent w/ ada/ pattern; Solve generic exists)
turn ~19: wrote Rating.Ntu/Size_Ua
turn ~27: wrote Shell_Jx(F,J,X), both-mixed F, temperatures_at; next: ada test + rust test + checker --plain; J2 pending
turn ~31: all 17 fns written; writing ada/tests/plain_ports_tests.adb replaying tests/data/{shell_f_h,shell_j_x,both_mixed_f}.tsv
