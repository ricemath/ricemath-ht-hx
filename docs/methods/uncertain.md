# Methods of src/uncertain.rs

A `Measured<T>` holds a value and a standard deviation, both in the unit of the quantity.

## Measured::new

Calculates: a measured number from a value and a standard deviation.

Steps in the code: if `std_dev` is finite and at least 0, return `Measured { value, std_dev }`; else `UncertainError::BadStdDev`.

Range and errors: `std_dev` finite and at least 0; the value is stored as given.

Definition: a constructor with a check; it has no formula.

## Measured::exact

Calculates: a measured number with no uncertainty.

Steps in the code: return `Measured { value, std_dev: 0 }`.

Range and errors: none.

Definition: a constructor; it has no formula.

## Measured accessors

Calculates: `value()` returns the stored value and `std_dev()` the stored standard deviation.

Steps in the code: each returns a copy of its field.

Range and errors: none.

Definition: field accessors; they have no formula.
