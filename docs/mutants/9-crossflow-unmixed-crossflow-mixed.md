13 mutants not caught before this row, 0 killed by this row (two tests added for the code around them), 7 listed as equivalent, 6 open (not killed, not shown equal).

## Equivalent mutants

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| `src/solve.rs` `solve_monotone`, `let lo_side_negative = g_lo < T::ZERO` | `<` to `<=` | `g_lo` is zero only when `f_lo == target`, and that case returns two lines above. |
| `src/solve.rs` `solve_monotone`, `if (gx < T::ZERO) == lo_side_negative` | `<` to `<=` | `gx` is zero only when `fx == target`, and that case returns just before. |
| `src/float.rs` `narrow_f64`, `(1_u64 << 52) \| fraction` (two places) | `\|` to `^` | `fraction` has 52 bits, so it shares no bit with `1 << 52`; `\|` and `^` give the same value. |
| `src/float.rs` `narrow_f64`, `sign \| magnitude` | `\|` to `^` | `magnitude` has at most 31 bits and `sign` is bit 31 or zero, so the two never share a bit. |
| `src/lmtd.rs` `log_mean`, `(hi - lo) / (hi.ln() - lo.ln())` | first `-` to `+` | This branch runs only when `hi / lo` overflows, so `lo / hi` is below the rounding step of `hi` and `hi - lo == hi + lo` in floating point. |
| `src/crossflow_mixed.rs` `crossflow_both_mixed_peak`, `let a = -(-t).exp_m1()` | delete `-` | `a` is used only as `a * a`, and the square of a number and of its negative are equal bits. |

## Open mutants (no test written in this row)

| Location | Mutation | State |
| --- | --- | --- |
| `src/crossflow_mixed.rs` `crossflow_both_mixed_effectiveness`, `ntu < 1/8` | `<` to `<=` | At exactly `ntu = 1/8` the series and the closed form may differ in the last bit. No reference value for that bit was available offline, so no test. |
| `src/crossflow_mixed.rs` `crossflow_both_mixed_peak`, `t < 1/8` | `<` to `<=` | Same case at `cr * n == 1/8` (for example `cr = 1/8`, `n = 1`). Not tested. |
| `src/crossflow_unmixed.rs` `series`, first loop, `lo_x <= m && m <= hi_x` | `&&` to `\|\|` | `m <= hi_x` always holds because `hi_x` is `top` for `cr <= 1`; the change adds weights below `eps^2` of the total for `m < lo_x`. Not shown bit-identical. |
| `src/crossflow_unmixed.rs` `series`, complement loop, `lo_x <= m && m <= hi_x` | `&&` to `\|\|` | Equal in practice: `m` is at least `lo_x` (the loop breaks at `m <= lo_x`) and at most `top == hi_x`, so both parts are true. Not proven for every input, so left open. |
| `src/crossflow_unmixed.rs` `series`, `g += if m < lo_y` | `<` to `<=` and to `==` | At `m == lo_y` the else branch gives `ty / tot_y`, which is 1 up to rounding. Not shown bit-identical. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| `src/crossflow_unmixed.rs` `window`, `while step > 0` | `>` to `>=` | No limit. `step` is `u32`; `step /= 2` keeps 0, so `step >= 0` is always true and the loop never ends. |
| `src/crossflow_unmixed.rs` `window`, `m -= 1` in `while m > 0` | `-=` to `/=` | No limit except the break `r <= eps2`. With `m` fixed the factor `m / z` is at most 1, and at integer `z` it is 1, so the loop can run forever. |
| `src/crossflow_unmixed.rs` `series`, `m -= 1` in `while m > floor_n` | `-=` to `/=` | No limit. `m` stays at `top`, so `m > floor_n` stays true. |
| `src/crossflow_unmixed.rs` `series`, `m -= 1` in the complement `loop` | `-=` to `/=` | No limit. `m` stays above `lo_x`, so the break `m <= lo_x` never fires. |

The code was not changed. These four lines are the only places where one changed operator removes the end of a loop; the real code ends each loop by the decrement of an integer.
