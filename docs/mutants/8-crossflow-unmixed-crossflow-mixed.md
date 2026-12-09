Mutants not caught before this row: 19; killed by this row: 6; listed as equivalent: 13 (8 exactly equivalent, 5 equivalent within one rounding).

# Mutants of row HX-MUTANTS-8

Tests: `tests/mutants_8_crossflow_unmixed_crossflow_mixed.rs` and the `#[cfg(test)]` modules of
`src/crossflow_unmixed.rs` and `src/shell_tube.rs`. cargo-mutants could not be run in the session
of this row (the command was not allowed there), so the mutants were applied by hand, with the
focused tests run against them. Line numbers are those of the mutation commit of the row; in
`src/float.rs` and `src/shell_tube.rs` the same code is now one line lower or higher.

## Killed (6)

| Location | Mutation | Test |
|---|---|---|
| src/crossflow_mixed.rs:217 | col 20 `<` to `==` | `both_mixed_at_an_ntu_whose_reciprocal_overflows` (applied by hand: fails with `NoValue`) |
| src/crossflow_unmixed.rs:69 | col 29 `*` to `+` | `crossflow_unmixed::tests::top_weight_is_below_epsilon_squared` (applied by hand: fails) |
| src/shell_tube.rs:234 | col 29 `*` to `/` | `shell_tube::tests::supremum_at_cr_one_is_n_sqrt2_over_n_sqrt2_plus_one` (applied by hand: fails) |
| src/shell_tube.rs:234 | col 24 `/` to `*` | Same test: the limit becomes `N w (N w + 1)`, above 1, not `N sqrt2 / (N sqrt2 + 1)`. |
| src/shell_tube.rs:234 | col 33 `+` to `*` | Same test: the limit becomes exactly 1. |
| src/shell_tube.rs:234 | col 33 `+` to `-` | Same test: the limit becomes `N w / (N w - 1)`, above 1. |

The test of row 7 named for `src/shell_tube.rs:234` col 29 (`two_shells_at_cr_one_below_the_supremum`)
does not kill it: the check `q <= 1` rejects 0.74 there too. The new test checks the limit itself
against exact mathematics.

## Equivalent: no input can tell them from the real code (8)

| Location | Mutation | Reason |
|---|---|---|
| src/crossflow_mixed.rs:441 | col 21 delete `-` | `a` is used only as `a * a`, so its sign does not change the result. |
| src/float.rs:110 | col 76 `\|` to `^` | `fraction` is below `1 << 52`, so the two operands share no set bit and `\|` equals `^`. |
| src/float.rs:111 | col 48 `\|` to `^` | Same as line 110: `fraction` has no bit 52. |
| src/float.rs:116 | col 25 `\|` to `^` | `magnitude` is at most `0x7f80_0000` (below bit 31) and `sign` is only bit 31, so they share no set bit. |
| src/lmtd.rs:62 | col 13 `-` to `+` | This branch runs only when `hi / lo` overflows, so `lo` is below `hi * 2^-1023`, far under half an ulp of `hi`, and `hi - lo` and `hi + lo` both round to `hi`. |
| src/solve.rs:72 | col 33 `<` to `<=` | `g_lo == 0` means `f_lo == target`, and the code above already returned `lo` for that case. |
| src/solve.rs:94 | col 16 `<` to `<=` | `gx == 0` means `fx == target`, and the line above already returned `x` for that case. |
| src/crossflow_unmixed.rs:217 | col 22 `&&` to `\|\|` | The loop starts at `m = top = hi_x` (`y <= x`, so `hi_y <= hi_x`) and breaks at `m <= lo_x`, so `lo_x <= m <= hi_x` is true at every test of this line. |

## Equivalent within one rounding: no test found (5)

| Location | Mutation | Reason |
|---|---|---|
| src/crossflow_mixed.rs:217 | col 20 `<` to `<=` | It differs only at `ntu = 1/8` exactly, where the Bernoulli series and `1/(1-exp(-ntu)) - 1/ntu` agree within a few ulp of `h`, and `h` is added to `c > 1`. |
| src/crossflow_mixed.rs:433 | col 23 `<` to `<=` | It differs only when the solver evaluates the derivative at `cr * n` exactly `1/8`, where the series and the closed form agree to rounding. |
| src/crossflow_unmixed.rs:194 | col 22 `&&` to `\|\|` | The only extra terms are at `m < lo_x`, where `rx` is already below `EPSILON^2` and still falls, so they add nothing to `s` at f64 precision. |
| src/crossflow_unmixed.rs:229 | col 19 `<` to `<=` | At `m == lo_y`, `ty` holds every weight of the window of y, so `ty / tot_y` is 1 within one rounding, and the mutant uses `1.0`. |
| src/crossflow_unmixed.rs:229 | col 19 `<` to `==` | `lo_y <= lo_x <= m` in this loop (`y <= x`), so `m < lo_y` is never true; only `m == lo_y` changes, as in the row above. |

## Timeouts (4)

| Location | Mutation | Iteration limit |
|---|---|---|
| src/crossflow_unmixed.rs:74 (window) | `>` to `>=` | None: `step` reaches 0 and stays 0, so `while step >= 0` never ends. |
| src/crossflow_unmixed.rs:98 (window) | `-=` to `/=` | None: `m /= 1` keeps `m`; with integer `z` (`m == z`) `r` stays 1 and never reaches `eps2`. |
| src/crossflow_unmixed.rs:203 (series) | `-=` to `/=` | None: `m` stays at `top > floor_n`, so `while m > floor_n` never ends. |
| src/crossflow_unmixed.rs:230 (series) | `-=` to `/=` | None: `m` stays at `top`, so the `m <= lo_x` break is never reached when `top > lo_x`. |

None of these loops has an iteration counter, so each changed line can make its loop run with no
limit. The code is not changed in this row.
