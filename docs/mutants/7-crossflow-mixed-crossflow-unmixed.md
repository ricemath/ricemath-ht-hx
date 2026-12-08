Mutants not caught before this row: 31; killed by this row: 14; listed as equivalent: 17 (9 exactly equivalent, 8 equivalent within one rounding).

# Mutants of row HX-MUTANTS-7

Tests: `tests/mutants_7_crossflow_mixed_crossflow_unmixed.rs` and the `#[cfg(test)]` module of
`src/float.rs`. cargo-mutants could not be run in the session of this row (the command was not
allowed there), so each mutant of the list was applied by hand, one at a time, with the focused
tests run against it. Line numbers are those of the row's base.

## Killed (14)

| Location | Mutation | Test |
|---|---|---|
| src/crossflow_mixed.rs:154 | `<` to `<=` | `cmin_mixed_at_cr_epsilon_uses_the_general_form` |
| src/crossflow_unmixed.rs:168 | `<` to `<=` | `unmixed_at_cr_epsilon_uses_the_series` |
| src/crossflow_mixed.rs:436 | col 23 `/` to `%`; col 39 `*` to `+`; col 44 `-` to `+`; col 44 `-` to `/`; col 52 `/` to `%`; col 68 `*` to `+`; col 73 `+` to `*`; col 73 `+` to `-` (8) | `peak_ntu_is_smooth_where_the_series_meets_the_closed_form` |
| src/lmtd.rs:62 | `-` to `+` | `log_mean_with_an_overflowing_ratio` |
| src/lmtd.rs:276 | `<` to `<=` | `p_and_r_accepts_p_exactly_zero` |
| src/shell_tube.rs:234 | col 29 `*` to `/` | `two_shells_at_cr_one_below_the_supremum` |
| src/float.rs:106 | `>>` to `<<` | `float::tests::narrowing_a_nan_keeps_the_high_payload_only` |

## Equivalent: no input can tell them from the real code (9)

| Location | Mutation | Reason |
|---|---|---|
| src/crossflow_mixed.rs:441 | col 21 delete `-` | `a` is used only as `a * a`, so its sign does not change the result. |
| src/float.rs:110 | `\|` to `^` | `fraction` is below `1 << 52`, so the two operands share no set bit and `\|` equals `^`. |
| src/float.rs:111 | `\|` to `^` | Same as line 110: `fraction` has no bit 52. |
| src/float.rs:116 | `\|` to `^` | `magnitude` is at most 31 bits (the comment on line 114 and `try_from` cap it below bit 31) and `sign` is only bit 31. |
| src/solve.rs:72 | `<` to `<=` | `g_lo == 0` means `f_lo == target`, and line 63 already returned `lo` for that case. |
| src/solve.rs:94 | `<` to `<=` | `gx == 0` means `fx == target`, and line 90 already returned `x` for that case. |
| src/crossflow_unmixed.rs:194 | `&&` to `\|\|` | `x >= y`, so `hi_x >= hi_y` and `m <= top = hi_x`; the only extra terms are at `m < lo_x`, where `rx` is below `EPSILON^2` and adds nothing at f64 precision. |
| src/crossflow_unmixed.rs:217 | `&&` to `\|\|` | The loop breaks at `m <= lo_x` and starts at `top = hi_x`, so `lo_x <= m <= hi_x` holds at every test of this line. |
| src/crossflow_mixed.rs:433 | `<` to `<=` | It differs only when the solver evaluates the derivative at `cr * n` exactly `1/8`, where the series and the closed form agree to rounding; the bisection points of `solve_monotone` do not hit it for any tested `cr`. |

## Equivalent within one rounding: no test found (8)

| Location | Mutation | Reason |
|---|---|---|
| src/crossflow_mixed.rs:217 | `<` to `<=` | It differs only at `ntu = 1/8` exactly, where the Bernoulli series and `1/(1-exp(-ntu)) - 1/ntu` agree within a few ulp of `h`, and `h` is added to `c > 1`. |
| src/crossflow_mixed.rs:217 | `<` to `==` | Below `ntu = 1/8` the closed form loses about `EPSILON / ntu` absolute in `h`, but `c` is about `1 / ntu` too, so the result moves by under one ulp. |
| src/crossflow_unmixed.rs:69 | `*` to `+` | `eps2` becomes `2 EPSILON`; the Poisson tails cut off there are below `2 EPSILON` of a sum near 1, so the series result moves by under one ulp. |
| src/crossflow_unmixed.rs:229 | `<` to `<=` | At `m == lo_y`, `ty / tot_y` is the whole window over its own total, which is 1 within one rounding, and the mutant uses `1.0`. |
| src/crossflow_unmixed.rs:229 | `<` to `==` | `lo_y <= lo_x <= m` in this loop, so `m < lo_y` is never true; only `m == lo_y` changes, as in the row above. |
| src/shell_tube.rs:234 | col 24 `/` to `*` | The limit grows above the supremum, but the check `q <= 1` on line 216 rejects the same effectiveness values, except within rounding at the supremum. |
| src/shell_tube.rs:234 | col 33 `+` to `*` | The limit becomes 1; the check `q <= 1` rejects the same values, as above. |
| src/shell_tube.rs:234 | col 33 `+` to `-` | The limit becomes `nw / (nw - 1) > 1`; the check `q <= 1` rejects the same values, as above. |

## Timeouts (4)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/crossflow_unmixed.rs:74 (window) | `>` to `>=` | None: `step` reaches 0 and stays 0, so `while step >= 0` never ends. |
| src/crossflow_unmixed.rs:98 (window) | `-=` to `/=` | None: `m` stays the same; with integer `z` (`m == z`) `r` stays 1 and never reaches `eps2`. |
| src/crossflow_unmixed.rs:203 (series) | `-=` to `/=` | None: `m` stays at `top > floor_n`, so `while m > floor_n` never ends. |
| src/crossflow_unmixed.rs:230 (series) | `-=` to `/=` | None: `m` stays at `top`, so the `m <= lo_x` break is never reached when `top > lo_x`. |

None of these loops has an iteration counter. The code is not changed in this row.
