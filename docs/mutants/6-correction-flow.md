Mutants not caught before this row: 2; killed by this row: 2; listed as equivalent: 0.

The mutant `src/correction.rs:148` (`shell_tube_correction_factor`, `>` to `>=`) is killed by
`one_shell_above_the_one_two_limit_gives_the_one_two_error` in `tests/mutants_6_correction_flow.rs`.
With `>=`, one shell also takes the multi-shell limit check; for one shell with `P` above the
1-2 limit (for example `P = 0.9`, `R = 1`) that check then returns `Error::NoValue` with the
multi-shell reason, and the test compares the whole error value with the 1-2 reason.

The mutant `src/flow.rs:245` (`counterflow_temperatures_at`, `/` to `*` in `t_cold_in + q / c_cold`)
is killed by `counterflow_with_larger_hot_capacity_keeps_the_energy_balance` and its `f32` twin.
The line runs only when `c_hot > c_cold`, which no fixture row covers; with `c_cold != 1` the
changed code breaks the energy balance `c_hot (h(0) - h(z)) = c_cold (c(0) - c(z))`, which
the tests check at five values of `z`.

No mutant of `src/correction.rs` or `src/flow.rs` is listed as equivalent: the table of
equivalent mutants is empty.

| location | mutation | reason it is equivalent |
| --- | --- | --- |
