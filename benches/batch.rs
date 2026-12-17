//! Repeatable batch timings without a benchmark dependency.
//! Run with `cargo bench --bench batch -- --test --ignored --nocapture`.

use core::hint::black_box;
use ricemath_ht_hx::batch::{batch_kernel, p_and_r_batch};
use ricemath_ht_hx::{Error, Float, lmtd::p_and_r};
use std::io::{self, Write};
use std::time::Instant;

// The default Cargo bench harness runs this ignored test only on explicit request.
#[test]
#[ignore = "manual timings; use --ignored --nocapture"]
fn measure() -> Result<(), Box<dyn core::error::Error>> {
    let mut output = io::stdout().lock();
    writeln!(output, "Kernel: {}", batch_kernel())?;
    writeln!(
        output,
        "| Type | Elements | Scalar loop (ns/element) | Batch (ns/element) |"
    )?;
    writeln!(output, "|---|---:|---:|---:|")?;
    for n in [64, 1000, 100_000] {
        measure_type::<f32>("f32", n, &mut output)?;
        measure_type::<f64>("f64", n, &mut output)?;
    }
    Ok(())
}

fn timing(mut run: impl FnMut(), repeats: u32, n: u32) -> f64 {
    // Warm caches and code before seven independent samples. Report the median.
    for _ in 0..repeats {
        run();
    }
    let mut samples = [0.0; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(repeats) / f64::from(n);
    }
    samples.sort_by(f64::total_cmp);
    samples[3]
}

fn measure_type<T: Float>(
    kind: &str,
    n: u32,
    output: &mut impl Write,
) -> Result<(), Box<dyn core::error::Error>> {
    let a: Vec<T> = (0..n)
        .map(|i| T::from_f64(20.0 + f64::from(i % 97) / 16.0))
        .collect();
    let b: Vec<T> = a.iter().map(|v| *v + T::from_f64(10.0)).collect();
    let c: Vec<T> = a.iter().map(|v| *v + T::from_f64(80.0)).collect();
    let d: Vec<T> = c.iter().map(|v| *v - T::from_f64(15.0)).collect();
    let mut out: Vec<Result<[T; 2], Error>> = vec![Ok([T::ZERO; 2]); a.len()];
    let repeats = (2_000_000 / n).max(1);
    let scalar = timing(
        || {
            let inputs = black_box((&a, &b, &c, &d));
            for ((((a, b), c), d), slot) in inputs
                .0
                .iter()
                .zip(inputs.1)
                .zip(inputs.2)
                .zip(inputs.3)
                .zip(&mut out)
            {
                *slot = p_and_r(*a, *b, *c, *d);
            }
            black_box(&out);
        },
        repeats,
        n,
    );
    let expected = out.clone();
    assert!(p_and_r_batch(&a, &b, &c, &d, &mut out).is_ok());
    for (actual, expected) in out.iter().zip(&expected) {
        let actual = actual.as_ref().map(|v| v.map(|x| x.to_f64().to_bits()));
        let expected = expected.as_ref().map(|v| v.map(|x| x.to_f64().to_bits()));
        assert_eq!(actual, expected);
    }
    let batch = timing(
        || {
            let (a, b, c, d) = black_box((&a, &b, &c, &d));
            assert!(p_and_r_batch(a, b, c, d, &mut out).is_ok());
            black_box(&out);
        },
        repeats,
        n,
    );
    writeln!(output, "| {kind} | {n} | {scalar:.3} | {batch:.3} |")?;
    Ok(())
}
