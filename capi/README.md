# C library

The build, units, errors and examples are in [the C API page](../docs/c-api.md).

## Number types

Plain names take `double`; `_f32` names take and return `float`.
`rm_hx_counterflow_effectiveness(3.0, 1.0, &out, NULL)` writes `0.75`.
For example, `rm_hx_counterflow_effectiveness_f32(3.0f, 1.0f, &out, NULL)`
writes `0.75f`.

`_ratio` names take `rm_ratio`, a pair of signed 64-bit integers `num` and `den`.
The denominator must be nonzero. Rounded forms return the same double result
as the plain function. For example, `rm_hx_counterflow_effectiveness_ratio`
with `{3, 1}` and `{1, 1}` writes `0.75`.
The exact form `rm_hx_shell_f_correction_factor_ratio` with `{1, 2}` and `{1, 1}`
writes the ratio `{1, 1}`. An exact result that does not fit in `rm_ratio` is an error.

`_i64` takes signed 64-bit integers and has the same output as `_ratio`.
For example, `rm_hx_counterflow_effectiveness_i64(3, 1, &out, NULL)` writes `0.75`.
Use this form because C silently converts an `int64_t` to `double`, even above
2^53. An `int32_t` fits in `_i64` without loss. Rounded forms reject integers
that a double cannot hold exactly, including 2^53 + 1. A ratio that reduces to
such an integer is rejected too.

The index excludes ratio and integer forms of `mean_temperature_difference`
and `ua_from_temperatures`: their Rust ratio forms are unavailable because
the generator cannot resolve the arrangement type. The existing f32 forms remain.
`p_and_r_batch` has no C forms: its list inputs and per-item results are outside
the present C binding. `batch_kernel` has no number forms because it selects a
computing method and takes no real number. List inputs are not added by these forms. Pair outputs use two caller-owned output slots;
ratings and peaks use the same output structures as the plain functions.
No library allocation is needed.
