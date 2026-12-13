# ricemath-algebras

**Languages:** [Rust](https://github.com/ricemath/ricemath-algebras/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-algebras/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-algebras/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-algebras/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-algebras/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-algebras/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-algebras/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-algebras/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-algebras/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does arithmetic with numbers that have more than one part. A complex number has two parts. A quaternion has four. You use such numbers to describe turns in space, motion in space-time and slopes of curves. A game maker uses quaternions to turn a 3D model without a flip. A physicist uses split-complex numbers to add speeds that are near the speed of light. A programmer uses dual numbers to get the exact slope of a formula. The library gives you the product, the inverse, the exponential and more for all these numbers. For example, you can multiply two turns and get one turn that does both.

## Words to know

- **Element**: one number of an algebra. It is a list of parts, such as the 4 parts of a quaternion.
- **Algebra**: a set of elements with a way to add and multiply them.
- **Signature**: a short list of -1, 0 and 1 that picks the algebra. It has up to 6 values.
- **Doubling**: one step that makes an algebra twice as big. Six doublings give 64 parts.
- **Cayley-Dickson construction**: the rule that makes each new algebra from the one before.
- **Complex number**: a number with 2 parts. The second part squared is -1.
- **Quaternion**: a number with 4 parts. It describes turns in 3D space. The order of a product matters.
- **Octonion**: a number with 8 parts. The grouping of a product matters.
- **Sedenion**: a number with 16 parts.
- **Split-complex number**: a number with 2 parts. The second part squared is +1.
- **Split quaternion**: a number with 4 parts. It is the same as a 2 by 2 real matrix.
- **Dual number**: a number `[value, slope]`. The second part squared is 0. It gives exact slopes.
- **Conjugate**: the same element with the sign of every part changed except the real part.
- **Norm**: the squared size of an element.
- **Commutative**: the order of a product does not matter.
- **Associative**: the grouping of a product does not matter.
- **Rapidity**: the size of a boost. It has no unit and is not an ordinary angle.
- **`InvalidInput`**: the error for a wrong input, such as a wrong length or NaN.
- **`NoValue`**: the error when no finite answer exists.

## Products and norms

These functions multiply elements, flip them and measure their size.

### basis_product

**In plain words:** Tells you what you get when you multiply two basic building blocks of an algebra. You need it when you build your own products from the blocks.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `i`, `j`: the numbers of the two blocks, each from 0 up to `sig.dim() - 1`

**Result:** A sign (+1 or -1, or 0 when the algebra has a zero square) and the number of the block that results.

**It fails when:** `i` or `j` is outside its range (`InvalidInput`).

**Method:** Follows the doubling rule block by block.

### mul

**In plain words:** Multiplies two elements of the same algebra. You need it to combine two rotations, two split numbers or any two elements.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The product, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

**Method:** Applies the Cayley-Dickson doubling rule level by level.

### conj

**In plain words:** Flips the sign of every part of an element except its real part. You need it to find the partner that gives the squared size of an element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The conjugate, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); an `i64` part is the smallest `i64` and cannot change sign (`NoValue`).

**Method:** Negates every part except the first.

### norm

**In plain words:** Tells you the squared size of an element. It is the number that you divide by when you invert an element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)

**Result:** One number, the norm of `a`.

**It fails when:** `a` has the wrong length or holds NaN or infinity (`InvalidInput`); a square or a sum gets too big (`NoValue`).

**Method:** Adds each part squared, weighted by the signature.

## Division and algebra tests

These functions undo products and show how far an algebra is from the rules of school arithmetic.

### inverse

**In plain words:** Tells you the element that undoes `a`, the same as 1 divided by `a`. You need it to solve `a * x = 1`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that is not zero and has a norm that is not zero (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The inverse, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `a` is zero, its norm is zero, or a step gives no finite number (`NoValue`).

**Method:** Divides the conjugate by the norm.

### div_right

**In plain words:** Divides `a` by `b` when `b` stands on the right. You need it to solve `x * b = a`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).

**Method:** Multiplies `a` by the inverse of `b`.

### div_left

**In plain words:** Divides `a` by `b` when `b` stands on the left. You need it to solve `b * x = a`.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element (`f32` or `f64`), a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element that can be inverted, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The quotient, written into `out`.

**It fails when:** an input is invalid or `out` is too short (`InvalidInput`); `b` has no inverse or a step gives no finite number (`NoValue`).

**Method:** Multiplies the inverse of `b` by `a`.

### commutator

**In plain words:** Tells you how much the order of two elements changes their product. The answer is zero when order does not matter.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `a*b - b*a`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

**Method:** Computes both products and subtracts.

### associator

**In plain words:** Tells you how much the grouping of three elements changes their product. The answer is zero when grouping does not matter.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `b`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `c`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `(a*b)*c - a*(b*c)`, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a number gets too big for the type, or a step gives no finite number (`NoValue`).

**Method:** Computes both groupings and subtracts.

### is_commutative

**In plain words:** Tells you if the order of a product never matters in this algebra. The real and complex numbers pass; the quaternions do not.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks every pair of basic blocks.

### is_associative

**In plain words:** Tells you if the grouping of a product never matters in this algebra. The quaternions pass; the octonions do not.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks every triple of basic blocks.

### is_alternative

**In plain words:** Tells you if regrouping a product that repeats one element is safe in this algebra. The octonions pass; the sedenions do not.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the alternative law on the basic blocks.

### is_flexible

**In plain words:** Tells you if `(a*b)*a` equals `a*(b*a)` in this algebra.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the flexible law on the basic blocks.

### is_composition

**In plain words:** Tells you if the size of a product always equals the product of the sizes in this algebra. You need it to know if the algebra keeps sizes under products.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)

**Result:** `true` or `false`.

**It fails when:** it never fails.

**Method:** Checks the composition law on the basic blocks.

## Exponentials, logarithms and powers

These functions take the exponential, logarithm and power of an element of an algebra. Use `f32` or `f64`.

### exp

**In plain words:** Gives `e` raised to an element. You need it to turn a small rotation or boost into a full one.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The exponential, written into `out`.

**It fails when:** an input has the wrong length, or holds NaN or infinity, or `out` is too short (`InvalidInput`); or a step gives no finite number (`NoValue`).

**Method:** Splits the element into its real and other parts and uses the series of each part.

### ln

**In plain words:** Gives the natural logarithm of an element, the opposite of `exp`. You need it to find the rotation or boost that leads to an element.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** The logarithm, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); `a` is zero, a negative real number, or outside the set where the logarithm exists, or a step gives no finite number (`NoValue`).

**Method:** Splits the element into its real and other parts and uses the log of the size and the angle.

### powf

**In plain words:** Raises an element to a real power, such as 0.5 for a square root. You need it for smooth steps between two rotations.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element that has a logarithm, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `p`: the power, one finite real number (no unit)
- `out`: room for the answer, at least `sig.dim()` numbers

**Result:** `a` to the power `p`, written into `out`.

**It fails when:** `a` or `p` is invalid, or `out` is too short (`InvalidInput`); `ln` fails for `a`, or a step gives no finite number (`NoValue`).

**Method:** Computes `exp(p * ln(a))`.

## Split-complex numbers

A split-complex number has two parts. The square of its second part is +1. It describes boosts in a flat space-time with one space dimension.

### split_polar

**In plain words:** Turns a split-complex number into a radius and a boost size (rapidity). You need it to read how far and how fast something moves.

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers with the same unit; `z0` must be greater than `|z1|`

**Result:** `[rho, phi]`: the radius (same unit as `z`) and the rapidity (no unit; not an ordinary angle).

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); `z0 <= |z1|`, or a step gives no finite number (`NoValue`).

**Method:** `rho` is the square root of `z0^2 - z1^2`, and `phi` is the inverse hyperbolic tangent of `z1 / z0`.

### split_from_polar

**In plain words:** Builds a split-complex number from a radius and a rapidity. It is the reverse of `split_polar`.

**Inputs:**
- `rho`: radius, finite, 0 or more
- `phi`: rapidity, finite, no unit

**Result:** `[rho*cosh(phi), rho*sinh(phi)]`.

**It fails when:** `rho` is negative, or `rho` or `phi` is NaN or infinity (`InvalidInput`); `phi` is so large that the result overflows (`NoValue`).

**Method:** Multiplies the radius by the hyperbolic cosine and sine of the rapidity.

### to_null_basis

**In plain words:** Rewrites a split-complex number with two independent parts, one for each light-like direction. In these parts a product is a plain product of two numbers.

**Inputs:**
- `z`: `[z0, z1]`, two finite numbers

**Result:** `[z0 + z1, z0 - z1]`.

**It fails when:** `z` holds NaN or infinity (`InvalidInput`); a sum gets too big for the type (`NoValue`).

**Method:** Adds and subtracts the two parts.

### from_null_basis

**In plain words:** Turns the two light-like parts back into the usual two parts. It is the reverse of `to_null_basis`.

**Inputs:**
- `p`: `[p0, p1]`, two finite numbers (`f32` or `f64`)

**Result:** `[(p0 + p1)/2, (p0 - p1)/2]`.

**It fails when:** `p` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** Adds and subtracts the two parts, then halves them.

## Split quaternions

A split quaternion has four parts. It is the same as a 2 by 2 real matrix.

### split_quaternion_to_matrix

**In plain words:** Writes a split quaternion as a 2 by 2 matrix. You need it to use matrix tools on split quaternions.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers (no unit)

**Result:** Four numbers, the matrix in row order.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a sum or difference gets too big for the type (`NoValue`).

**Method:** Puts sums and differences of the four parts in the matrix cells.

### split_quaternion_from_matrix

**In plain words:** Reads a 2 by 2 matrix back as a split quaternion. It is the reverse of `split_quaternion_to_matrix`.

**Inputs:**
- `m`: four finite numbers, a matrix in row order (`f32` or `f64`)

**Result:** The four parts of the split quaternion.

**It fails when:** `m` holds NaN or infinity (`InvalidInput`); a step gives no finite number (`NoValue`).

**Method:** Adds and subtracts matrix cells and halves them.

### split_quaternion_kind

**In plain words:** Tells you what kind the vector part of a split quaternion is: 1 for elliptic, 0 for parabolic (also when the vector part is zero) and -1 for hyperbolic.

**Inputs:**
- `q`: `[q0, q1, q2, q3]`, four finite numbers; `q0` does not change the answer

**Result:** 1, 0 or -1.

**It fails when:** `q` holds NaN or infinity (`InvalidInput`); a square or a subtraction gets too big for the type (`NoValue`).

**Method:** Takes the sign of `q1^2 - q2^2 - q3^2`.

## Dual numbers and derivatives

A dual number `[value, slope]` carries a number and its rate of change. When you put it in a function, the answer carries the value and the exact slope of the function. All functions here use `f32` or `f64`.

### dual_sin

**In plain words:** Gives the sine of a number and its slope. Use it when you need the sine and its derivative in one call.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of sine is cosine.

### dual_cos

**In plain words:** Gives the cosine of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of cosine is minus sine.

### dual_tan

**In plain words:** Gives the tangent of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of tangent is one plus tangent squared.

### dual_sinh

**In plain words:** Gives the hyperbolic sine of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of sinh is cosh.

### dual_cosh

**In plain words:** Gives the hyperbolic cosine of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of cosh is sinh.

### dual_tanh

**In plain words:** Gives the hyperbolic tangent of a number and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of tanh is one minus tanh squared.

### dual_atan

**In plain words:** Gives the angle whose tangent is the number, and its slope.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`), or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of arctangent is one over one plus the square.

### dual_sqrt

**In plain words:** Gives the square root of a number and its slope. Use it for a positive value only.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit)

**Result:** A dual number `[f(value), f'(value) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

**Method:** Uses the rule that the slope of the square root is one over twice the root.

### dual_powf

**In plain words:** Raises a positive number to a real power and gives its slope. Use it when the power is not a whole number.

**Inputs:**
- `x`: a dual number `[value, slope]`, two finite numbers (no unit); the value must be greater than 0
- `p`: the power, one finite real number

**Result:** A dual number `[value^p, p * value^(p-1) * slope]`.

**It fails when:** an input is NaN or infinity (`InvalidInput`); the value is 0 or less, or a step gives no finite number (`NoValue`).

**Method:** Uses the power rule for the slope.

## Matrices and the seven-dimensional cross product

These functions turn products into matrices and give the cross product of 3D space in seven dimensions.

### left_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the left. You need it to run a product as a matrix by vector product.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for `n * n` numbers, where `n = sig.dim()`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).

**Method:** Fills each column with the product of `a` and one basic block.

### right_mul_matrix

**In plain words:** Gives the matrix that multiplies by `a` on the right.

**Inputs:**
- `sig`: the algebra, a `Signature` with 0 to 6 doublings (an element then has 1 to 64 numbers)
- `a`: an element, a list of exactly `sig.dim()` finite numbers (no unit; `i64`, `f32` or `f64`)
- `out`: room for `n * n` numbers, where `n = sig.dim()`

**Result:** The matrix in row order, written into `out`.

**It fails when:** `a` has the wrong length or holds NaN or infinity, or `out` is too short (`InvalidInput`); a number gets too big for the type (`NoValue`).

**Method:** Fills each column with the product of one basic block and `a`.

### cross7

**In plain words:** Gives a vector at a right angle to two vectors in seven dimensions. You need it for the 7D cross product of the octonions.

**Inputs:**
- `u`, `v`: each seven finite numbers, in the order `e1` to `e7`

**Result:** Seven numbers, the cross product.

**It fails when:** `u` or `v` holds NaN or infinity (`InvalidInput`); a product or sum gets too big for the type (`NoValue`).

**Method:** Takes the imaginary part of the octonion product of `(0, u)` and `(0, v)`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-algebras/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
