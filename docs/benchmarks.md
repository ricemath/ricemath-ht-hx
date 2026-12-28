# Batch measurements

`p_and_r_batch` is the only batch function. Each result has the same bits as
`lmtd::p_and_r` for that element. This applies to `f32` and `f64`.

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
Measured on 2026-12-27 with the optimized Cargo bench profile and default `std`.
The selected SIMD kernel was `avx2`. No NEON times were measured.

| Function | Type | Elements | Scalar loop (ns/element) | Batch scalar (ns/element) | Batch SIMD (ns/element) |
|---|---|---:|---:|---:|---:|
| p_and_r_batch | f32 | 64 | 17.950 | 16.075 | 4.792 |
| p_and_r_batch | f32 | 1000 | 16.393 | 17.212 | 4.493 |
| p_and_r_batch | f32 | 100000 | 18.423 | 16.852 | 5.094 |
| p_and_r_batch | f64 | 64 | 13.556 | 16.395 | 4.798 |
| p_and_r_batch | f64 | 1000 | 13.109 | 15.780 | 4.889 |
| p_and_r_batch | f64 | 100000 | 13.893 | 16.180 | 5.127 |

Lower times are better. Before the repair (measured 2026-12-15) the AVX2 batch took
13 to 100 ns per element and was slower than the scalar loop in every `f32` row and
in most `f64` rows (worst: `f32` at 64 elements, 91.484 ns against 13.580 ns).
After the repair, measured on 2026-12-27 (median of five runs for each column, the two
ways in turn), both kernels are about three times faster than the scalar loop.

Cause: the old kernel sent each element through `T::from_f64(x.to_f64())`, built an
array for each lane, and checked each lane alone. The `f32` conversion is not a plain
cast, so it dominated. The new kernels, one for `f32` and one for `f64`, load the slices
directly, check the full group with vector compares and one mask, and call the scalar
function only for a group with an invalid lane. The results are written without
conversion. The bits stay equal to `lmtd::p_and_r`. Both `p_and_r_batch` kernels (`f32`
and `f64`) keep their AVX2 path; no kernel was removed. The NEON kernel was not changed
and not measured.

Run these commands from the repository root. They use no new dependency and
need no network. Check that the first run reports `Kernel: avx2` or `Kernel: neon`.
A report of `Kernel: scalar` means that no SIMD kernel was measured.
The second command must report `Kernel: scalar`.

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench batch --features simd -- --test --ignored --nocapture
RICEMATH_HX_FORCE_SCALAR=1 nice -n 10 cargo bench --offline --locked -j 2 --bench batch --features simd -- --test --ignored --nocapture
```

The default Cargo test harness runs the timing test in the optimized bench
profile. `--test --ignored` selects that test. Normal tests skip its timing loop.
The scalar loop column comes from the first run. The batch scalar column comes
from the second run. Both builds use the same features. The build-time override
selects the scalar kernel in the second build.

Each timing is the median of seven samples after warm-up. A sample processes
about two million elements. Inputs vary by lane and are finite, valid temperatures.
Inputs and outputs pass through `black_box` on each call. Allocation and the
bit checks occur outside the timed loops. Each loop writes the same output layout.
The batch time includes length checks and kernel selection. The benchmark checks
the bits against the scalar loop before it measures the batch.
These times cover valid inputs with warm data. They do not measure error-heavy
inputs, cold data, or every possible temperature range.

`tests/doc_examples.rs::benchmark_document_table` checks the six rows and all
three time columns. `tests/doc_examples.rs::readme_simd_feature` checks the
README feature instructions and the statement about result bits.

# Plain call timings

These timings are the time per call of the three most used scalar functions at the
head of the branch that added `benches/plain_calls.rs`. They are the reference for the
rule that a caller who does not want uncertainty sees no change in speed.

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
Measured on 2026-12-23 with the optimized Cargo bench profile and default `std`.

| Function | Type | Time per call (ns) |
|---|---|---:|
| counterflow_effectiveness | f64 | 42.679 |
| counterflow_ntu | f64 | 46.290 |
| counterflow_lmtd | f64 | 34.886 |
| counterflow_effectiveness | f32 | 29.942 |
| counterflow_ntu | f32 | 29.814 |
| counterflow_lmtd | f32 | 43.924 |

Method: each sample makes 2,000,000 calls in a loop after one warm-up run of 200,000
calls. The reported time is the median of seven samples. The inputs change a little on
each call and pass through `black_box`, so the compiler cannot move the call out of the
loop. Every call has valid inputs. The sum of the results is kept, so the call is not
removed. The times include the loop and the input change. They change with processor
load and compiler. Compare two runs on the same machine only.

```sh
nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --test --ignored --nocapture
```
