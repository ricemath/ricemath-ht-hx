# Batch measurements

`p_and_r_batch` is the only batch function. Each result has the same bits as
`lmtd::p_and_r` for that element. This applies to `f32` and `f64`.

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, with AVX2.
Compiler: `rustc 1.100.1 (20ddd0171 2026-11-25)`.
Measured on 2026-12-15 with the optimized Cargo bench profile and default `std`.
The selected SIMD kernel was `avx2`. No NEON times were measured.

| Function | Type | Elements | Scalar loop (ns/element) | Batch scalar (ns/element) | Batch SIMD (ns/element) |
|---|---|---:|---:|---:|---:|
| p_and_r_batch | f32 | 64 | 13.580 | 19.799 | 91.484 |
| p_and_r_batch | f32 | 1000 | 11.366 | 16.009 | 75.375 |
| p_and_r_batch | f32 | 100000 | 13.112 | 26.766 | 102.782 |
| p_and_r_batch | f64 | 64 | 8.850 | 21.018 | 17.391 |
| p_and_r_batch | f64 | 1000 | 12.055 | 23.503 | 14.907 |
| p_and_r_batch | f64 | 100000 | 12.106 | 19.829 | 18.988 |

Lower times are better. AVX2 was slower than the scalar loop in every row.
It was also slower than the scalar batch for `f32`. The `f64` batch gain over
the scalar batch was small at 100,000 elements. These results do not show a
general speed gain from SIMD. Times can change with processor load and compiler.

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
