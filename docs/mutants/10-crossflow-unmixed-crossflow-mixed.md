13 mutants not caught before this row, 0 killed by this row (two boundary tests added; they pass with the real code and with the two `<=` changes on the sampled inputs), 7 listed as equivalent, 6 open (not killed, not shown equal).

The code was checked again by hand for the `<` to `<=` changes at `ntu = 1/8` and at `cr * n = 1/8`: the bits of the effectiveness (41 values of `cr`) and of the peak were the same with and without the change on the sampled inputs. That is not a proof, so they stay open. `cargo mutants` was not run again in this row.

## Equivalent mutants

| Location | Mutation | Why it is equal |
| --- | --- | --- |
| `src/solve.rs` `solve_monotone`, `let lo_side_negative = g_lo < T::ZERO` | `<` to `<=` | `g_lo` is zero only when `f_lo == target`, and that case returns two lines above. |
| `src/solve.rs` `solve_monotone`, `if (gx < T::ZERO) == lo_side_negative` | `<` to `<=` | `gx` is zero only when `fx == target`, and that case returns just before. |
| `src/float.rs` `narrow_f64`, `(1_u64 << 52) \| fraction` (two places) | `\|` to `^` | `fraction` has 52 bits, so it shares no bit with `1 << 52`; `\|` and `^` give the same value. |
| `src/float.rs` `narrow_f64`, `sign \| magnitude` | `\|` to `^` | `magnitude` has at most 31 bits and `sign` is bit 31 or zero, so the two never share a bit. |
| `src/lmtd.rs` `log_mean`, `(hi - lo) / (hi.ln() - lo.ln())` | first `-` to `+` | This branch runs only when `hi / lo` overflows, so `lo` is below the rounding step of `hi` and `hi - lo == hi + lo` in floating point. |
| `src/crossflow_mixed.rs` `crossflow_both_mixed_peak`, `let a = -(-t).exp_m1()` | delete `-` | `a` is used only as `a * a`, and the square of a number and of its negative are equal bits. |

## Open mutants

| Location | Mutation | State |
| --- | --- | --- |
| `src/crossflow_mixed.rs` `crossflow_both_mixed_effectiveness`, `ntu < 1/8` | `<` to `<=` | Same bits on sampled inputs; no reference value for the last bit offline. |
| `src/crossflow_mixed.rs` `crossflow_both_mixed_peak`, `t < 1/8` | `<` to `<=` | Same case at `cr * n == 1/8`; the solver rarely reaches that value exactly. |
| `src/crossflow_unmixed.rs` `series`, first loop, `lo_x <= m && m <= hi_x` | `&&` to `\|\|` | `m <= hi_x` holds for `cr <= 1`; the change adds weights below `eps^2` of the total. Not shown bit-identical. |
| `src/crossflow_unmixed.rs` `series`, complement loop, `lo_x <= m && m <= hi_x` | `&&` to `\|\|` | `m` is at least `lo_x` and at most `hi_x` in the loop, so both parts are true; not proven for every input. |
| `src/crossflow_unmixed.rs` `series`, `g += if m < lo_y` | `<` to `<=` and to `==` | At `m == lo_y` the else branch gives `ty / tot_y`, which is 1 up to rounding. Not shown bit-identical. |

## Mutants with a test run over 120 seconds

| Location | Mutation | Iteration limit? |
| --- | --- | --- |
| `src/crossflow_unmixed.rs` `window`, `while step > 0` | `>` to `>=` | No limit. `step` is `u32`; `step /= 2` keeps 0, so `step >= 0` is always true and the loop never ends. |
| `src/crossflow_unmixed.rs` `window`, `m -= 1` in `while m > 0` | `-=` to `/=` | No limit except the break `r <= eps2`; with `m` fixed the loop can run forever. |
| `src/crossflow_unmixed.rs` `series`, `m -= 1` in `while m > floor_n` | `-=` to `/=` | No limit. `m` stays at `top`, so `m > floor_n` stays true. |
| `src/crossflow_unmixed.rs` `series`, `m -= 1` in the complement `loop` | `-=` to `/=` | No limit. `m` stays above `lo_x`, so the break `m <= lo_x` never fires. |

The code was not changed. These four lines are the only places where one changed operator removes the end of a loop.
