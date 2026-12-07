Mutants not caught before this row: 1; killed by this row: 1; listed as equivalent: 0.

The mutant `src/correction.rs:138` (`shell_tube_correction_factor`, `||` to `&&`) is killed by
`tests/mutants_4_correction.rs`. With `&&`, an input where only `P = 1` or only `P R >= 1`
holds passes the guard; the 1-2 limit check or the final value check then returns
`Error::NoValue` with another reason, and the tests compare the whole error value.

No mutant of `src/correction.rs` is listed as equivalent: the table of equivalent mutants is empty.
