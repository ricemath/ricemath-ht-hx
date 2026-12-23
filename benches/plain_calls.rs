//! Time per call of the three most used scalar functions, without a benchmark dependency.
//! Run with `cargo bench --bench plain_calls -- --test --ignored --nocapture`.

use core::hint::black_box;
use ricemath_ht_hx::{Float, counterflow_effectiveness, counterflow_lmtd, counterflow_ntu};
use std::io::{self, Write};
use std::time::Instant;

const CALLS: u32 = 2_000_000;

// The default Cargo bench harness runs this ignored test only on explicit request.
#[test]
#[ignore = "manual timings; use --ignored --nocapture"]
fn measure() -> Result<(), Box<dyn core::error::Error>> {
    let mut output = io::stdout().lock();
    writeln!(output, "| Function | Type | Time per call (ns) |")?;
    writeln!(output, "|---|---|---:|")?;
    measure_type::<f64>("f64", &mut output)?;
    measure_type::<f32>("f32", &mut output)?;
    Ok(())
}

/// Median of seven samples after one warm-up run; each sample makes `CALLS` calls.
fn timing(mut run: impl FnMut(u32) -> f64) -> f64 {
    black_box(run(CALLS / 10));
    let mut samples = [0.0_f64; 7];
    for sample in &mut samples {
        let start = Instant::now();
        black_box(run(CALLS));
        *sample = start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS);
    }
    samples.sort_by(f64::total_cmp);
    samples[3]
}

fn measure_type<T: Float>(label: &str, output: &mut impl Write) -> io::Result<()> {
    // The input varies a little on each call so that the compiler cannot hoist the call.
    let vary = |i: u32| T::from_f64(f64::from(i % 64) * 1e-3);
    let eff = timing(|n| {
        let mut sum = 0.0;
        for i in 0..n {
            let ntu = T::from_f64(1.0) + vary(i);
            let cr = T::from_f64(0.5) + vary(i) * T::from_f64(0.5);
            sum += counterflow_effectiveness(black_box(ntu), black_box(cr)).map_or(0.0, T::to_f64);
        }
        sum
    });
    let ntu = timing(|n| {
        let mut sum = 0.0;
        for i in 0..n {
            let e = T::from_f64(0.5) + vary(i) * T::from_f64(0.5);
            let cr = T::from_f64(0.5) + vary(i) * T::from_f64(0.5);
            sum += counterflow_ntu(black_box(e), black_box(cr)).map_or(0.0, T::to_f64);
        }
        sum
    });
    let lmtd = timing(|n| {
        let mut sum = 0.0;
        for i in 0..n {
            let a = T::from_f64(400.0) + vary(i);
            let b = T::from_f64(330.0) + vary(i);
            let r = counterflow_lmtd(
                black_box(a),
                black_box(T::from_f64(340.0)),
                black_box(T::from_f64(300.0)),
                black_box(b),
            );
            sum += r.map_or(0.0, T::to_f64);
        }
        sum
    });
    writeln!(output, "| counterflow_effectiveness | {label} | {eff:.3} |")?;
    writeln!(output, "| counterflow_ntu | {label} | {ntu:.3} |")?;
    writeln!(output, "| counterflow_lmtd | {label} | {lmtd:.3} |")
}
