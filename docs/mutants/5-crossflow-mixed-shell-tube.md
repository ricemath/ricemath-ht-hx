Not caught before this row: 40. Killed by this row: not yet measured (filtered run partial: 18 of the 40 still missed so far, 22 not yet reported). Listed as equivalent: 7.

# Mutants of row HX-MUTANTS-5

Tests: `tests/mutants_5_crossflow_mixed_shell_tube.rs`. The full command of the row was started but
needs about 3 hours on a loaded machine; a filtered run (`--re` on the 40 listed lines, 160 mutants)
was used. At the time of writing 59 of the 160 had a result; the counts above use that partial result
and the source reasons below. The filtered run was started before the `cr = 1.0` case was added to
`shell_tube_inverse_limit_follows_the_forward_limit`, which targets `src/shell_tube.rs:234`.

## Equivalent

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:110:76 | `\|` to `^` | `1 << 52` and `fraction` (bits 0..51) share no bit, so or and xor give the same value. |
| src/float.rs:111:48 | `\|` to `^` | Same disjoint operands `1 << 52` and `fraction` as line 110. |
| src/float.rs:116:25 | `\|` to `^` | `magnitude` is at most 31 bits after `u32::try_from`, and `sign` is only bit 31. |
| src/solve.rs:72:33 | `<` to `<=` | `g_lo == 0` is not possible here because `f_lo == target` returned before, and `x - y == 0` only when `x == y` for finite floats with gradual underflow. |
| src/solve.rs:94:16 | `<` to `<=` | `gx == 0` is not possible because `fx == target` returned on the line before. |
| src/crossflow_mixed.rs:441:21 | delete `-` | `a` is used only as `a * a`, so its sign does not change the result. |
| src/crossflow_mixed.rs:217:20 | `<` to `<=` | At `ntu = 1/8` the series and the closed form give the same bits (`tests/mutants_2_crossflow_mixed.rs`, `both_mixed_switch_at_one_eighth`, asserts the closed-form bits there). |

## Not killed (difference below one rounding, or path not reached)

| Location | Mutation | Reason |
|---|---|---|
| src/float.rs:106:41 | `>>` to `<<` | NaN narrowing; the test `narrowing_to_f32_matches_ieee_rounding` did not kill it, so `<f32 as Float>::from_f64` does not seem to reach `narrow_f64` for NaN; open. |
| src/crossflow_mixed.rs:154:11 | `<` to `<=` | At `cr = EPSILON` the first-order term is at most about `0.54 EPSILON` relative, at or below half an ulp of the result. |
| src/crossflow_mixed.rs:217:20 | `<` to `==` | For `ntu < 1/8` the closed form loses about `ulp(1/ntu)` in `h`, but `c` is about `1/ntu`, so the error in `1/(h + c)` stays near one rounding. |
| src/crossflow_mixed.rs:433:23 | `<` to `<=` | The branch changes only when `cr * n` is exactly `1/8`; both branches agree within rounding there. |
| src/crossflow_mixed.rs:436 (7 mutants: 23 `/`->`%`, 39 `*`->`+`, 44 `-`->`+`, 44 `-`->`/`, 68 `*`->`+`, 73 `+`->`*`, 73 `+`->`-`) | series of `h1` | Not killed by the oracle check at `cr = 1e-6` within 8 ulps; open, needs a peak point where the solver evaluates the series branch with a visible effect. |

Not yet reported by the filtered run (no result when this file was written): src/crossflow_mixed.rs:105, 390;
src/crossflow_unmixed.rs:69, 168, 194, 217, 229; src/lmtd.rs:62, 227, 276, 277; src/shell_tube.rs:234, 264,
301, 376. Each has a test in the new file except the `crossflow_unmixed.rs` lines, whose changes move the
series by less than one rounding (window cut at `EPSILON^2` relative weight, terms outside the window, and
`G(m)` at `m = lo_y` where `ty / tot_y` is 1 within rounding).

## TIMEOUT mutants (over 120 s)

| Location | Mutation | Iteration limit? |
|---|---|---|
| src/crossflow_unmixed.rs:74:16 | `>` to `>=` | No: `step` reaches 0 and `0 / 2` stays 0, so `while step >= 0` never ends. |
| src/crossflow_unmixed.rs:98:11 | `-=` to `/=` | No: `m` stays fixed; the loop ends only when `r <= EPSILON^2`, which never happens when `m == z`. |
| src/crossflow_unmixed.rs:203:11 | `-=` to `/=` | No: `m` stays above `floor_n`, so `while m > floor_n` never ends. |
| src/crossflow_unmixed.rs:230:11 | `-=` to `/=` | No: `m` stays fixed, so the `m <= lo_x` break is never reached when `top > lo_x`. |
