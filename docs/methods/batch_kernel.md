# Methods of src/batch/kernel.rs

## batch_kernel

Calculates: the name of the lane kernel that the batch functions use.

Steps in the code: with the `simd` feature and `crate::simd::available()` true, the result is `"neon"` on aarch64, else `"avx2"`;
otherwise `"scalar"`.

Range and errors: none; the function has no input and gives no error.

Definition: a string chosen by the build features and the CPU test; it has no formula.
