# Exact numbers in the Rust sources

An exact number has no measurement in it: an integer, a fraction of two integers in a formula
(1/2, 4/405), a number that a standard defines, a mathematical constant (pi, ln 10). It is rounded
to the float type one time only.

## Rule

- a. A fraction is two integers and one division in the float type (`1.0 / 3.0`), never `0.3333333333333333`.
- b. Combine exact factors before the rounding: (2/3) * (9/4) is the one fraction 3/2.
- c. Fewest roundings: for 1/q divide by the integer (`x / 3.0`); else multiply by one constant.
- d. An integer exponent is a product or `powi`; 1/2 is `sqrt`, 1/3 is `cbrt`; another fixed p/q is `pow` with the one constant.
- e. A mathematical constant comes from `core::f64::consts` (or `f32`), or it is one constant with 17 significant digits and its exact formula in a comment. A number that a standard defines has all its digits.
- f. A power of ten is `1eN` with N of 0 or more; never a negative power of ten: divide (`x / 1e7`).
- g. A measured, fitted or chosen number is not exact: it is written as the source prints it, with the mark `cited`.

## Check

`python3 -I tools/check_exact_numbers.py` reads the code of each file of `tools/exact_scope.txt`
up to a line `#[cfg(test)]`. It ignores comments, strings, raw strings and character literals.
A decimal literal passes when its value is an integer or has a power of two as its denominator,
or when a mark covers it. Marks (each needs text after the colon):

- `// cited: SOURCE` on the line, or `// cited-begin: SOURCE` to `// cited-end`: rule g.
- `// exact-ok: REASON` on the line: a tolerance or a limit of an algorithm, never a formula number.
- `// exact-ok-begin: REASON` to `// exact-ok-end`: a table of constants of rule e; the reason gives the formula or generator.

`python3 -I tools/check_exact_numbers.py --self-test` tests the check on text in memory.
The gate runs both in `tools/gate.d/15-exact-numbers.sh`.

## Scope

The scope has 21 files. These hand-written files are not in the scope; each has refused
literals to correct in a later task:

| File | Refused literals |
| --- | --- |
| src/crossflow_unmixed.rs | 6 |
| src/uncertain_hx.rs | 4 |
| src/shell_f_h.rs | 1 |
| src/shell_j_x.rs | 1 |
| src/uncertain.rs | 1 |
| src/uncertain_part3.rs | 1 |
