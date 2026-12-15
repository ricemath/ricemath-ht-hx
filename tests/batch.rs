//! Batch API: each lane has the bits or the error of the scalar function.

use ricemath_ht_hx::batch::{BatchError, batch_kernel, p_and_r_batch};
use ricemath_ht_hx::lmtd::p_and_r;
use ricemath_ht_hx::{Error, Float};

type Lane<T> = Result<[T; 2], Error>;

fn same<T: Float>(a: &Lane<T>, b: &Lane<T>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => {
            x[0].to_f64().to_bits() == y[0].to_f64().to_bits()
                && x[1].to_f64().to_bits() == y[1].to_f64().to_bits()
        }
        _ => a == b,
    }
}

fn run<T: Float>(rows: &[[T; 4]]) {
    let col = |i: usize| rows.iter().map(|r| r[i]).collect::<Vec<T>>();
    let (a, b, c, d) = (col(0), col(1), col(2), col(3));
    let mut out = vec![Ok([T::ZERO; 2]); rows.len()];
    p_and_r_batch(&a, &b, &c, &d, &mut out).unwrap();
    for (i, r) in rows.iter().enumerate() {
        assert!(same(&out[i], &p_and_r(r[0], r[1], r[2], r[3])), "lane {i}");
    }
}

fn fixture_rows<T: Float>(text: &str) -> Vec<[T; 4]> {
    text.lines()
        .filter(|s| !s.starts_with('#'))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[0] == "p_and_r")
        .map(|f| [2, 3, 4, 5].map(|i| T::from_f64(f[i].parse().unwrap())))
        .collect()
}

#[test]
fn fixture_rows_f64() {
    let rows = fixture_rows::<f64>(include_str!("data/mean_difference.tsv"));
    assert_ne!(rows.len(), 0);
    run(&rows);
}

#[test]
fn fixture_rows_f32() {
    let rows = fixture_rows::<f32>(include_str!("data/mean_difference_f32.tsv"));
    assert_ne!(rows.len(), 0);
    run(&rows);
}

#[test]
fn lane_counts() {
    for n in [0_u32, 1, 3, 4, 5, 7, 8, 9, 63, 64, 65, 200] {
        let rows: Vec<[f64; 4]> = (0..n)
            .map(|i| {
                [
                    20.0 + f64::from(i) * 0.1,
                    40.0 + f64::from(i) * 0.3,
                    100.0,
                    80.0,
                ]
            })
            .collect();
        run(&rows);
        run(&rows
            .iter()
            .map(|r| r.map(<f32 as Float>::from_f64))
            .collect::<Vec<_>>());
    }
}

#[test]
fn bad_lane_only() {
    let mut rows = vec![[20.0_f64, 40.0, 100.0, 80.0]; 70];
    rows[3][0] = f64::NAN;
    rows[66][1] = f64::INFINITY;
    rows[10] = [20.0, 20.0, 100.0, 80.0];
    run(&rows);
    let mut out = vec![Ok([0.0_f64; 2]); 70];
    let mut d = vec![80.0_f64; 70];
    d[5] = f64::NAN;
    let (a, b, c) = (vec![20.0_f64; 70], vec![40.0_f64; 70], vec![100.0_f64; 70]);
    p_and_r_batch(&a, &b, &c, &d, &mut out).unwrap();
    assert!(out[5].is_err());
    assert_eq!(out[4], Ok([0.25, 1.0]));
    assert_eq!(out[6], Ok([0.25, 1.0]));
}

#[test]
fn length_errors_write_nothing() {
    let three = [1.0_f64; 3];
    let two = [1.0_f64; 2];
    let mark: Lane<f64> = Ok([7.0; 2]);
    for bad in 0..5 {
        let mut out = [mark; 3];
        let mut out_short = [mark; 2];
        let s = |i: usize| if i == bad { &two[..] } else { &three[..] };
        let o: &mut [Lane<f64>] = if bad == 4 { &mut out_short } else { &mut out };
        let r = p_and_r_batch(s(0), s(1), s(2), s(3), o);
        let (expected, got) = if bad == 0 { (2, 3) } else { (3, 2) };
        assert_eq!(r, Err(BatchError::LengthMismatch { expected, got }));
        assert!(out.iter().chain(out_short.iter()).all(|x| *x == mark));
    }
}

#[test]
fn kernel_name() {
    let expected = "scalar";
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    let expected = if option_env!("RICEMATH_HX_FORCE_SCALAR").is_none() {
        "neon"
    } else {
        expected
    };
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") && option_env!("RICEMATH_HX_FORCE_SCALAR").is_none() {
        assert_eq!(batch_kernel(), "avx2");
        return;
    }
    assert_eq!(batch_kernel(), expected);
}

/// Given the build-time scalar override, when queried, then the scalar kernel is selected.
#[test]
fn forced_scalar() {
    if option_env!("RICEMATH_HX_FORCE_SCALAR").is_some() {
        assert_eq!(batch_kernel(), "scalar");
    }
}

/// Given extreme and signed inputs, when either kernel runs, then bits and errors match.
#[test]
fn extreme_lanes() {
    fn check<T: Float>() {
        let values = [
            T::ZERO,
            -T::ZERO,
            T::MIN_POSITIVE,
            T::from_f64(T::MIN_POSITIVE.to_f64() * T::EPSILON.to_f64()),
            T::MAX,
            -T::MAX,
            T::NAN,
            T::from_f64(f64::INFINITY),
            T::ONE,
        ];
        let mut rows = Vec::new();
        for a in values {
            for b in values {
                rows.push([a, b, T::ONE, -T::ONE]);
                rows.push([T::ZERO, T::ONE, a, b]);
            }
        }
        run(&rows);
    }
    check::<f32>();
    check::<f64>();
}

/// Given ARM64 with SIMD enabled, when queried, then NEON runs unless forced scalar.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[test]
fn neon_kernel_selected() {
    let expected = if option_env!("RICEMATH_HX_FORCE_SCALAR").is_some() {
        "scalar"
    } else {
        "neon"
    };
    assert_eq!(batch_kernel(), expected);
}

/// Given benchmark docs, when read, then each size and type has all three timings.
#[test]
fn benchmark_document_table() {
    let doc = std::fs::read_to_string("docs/benchmarks.md").unwrap();
    assert!(doc.contains("cargo bench --offline --locked -j 2 --bench batch"));
    assert!(doc.contains("RICEMATH_HX_FORCE_SCALAR=1"));
    assert!(doc.contains("rustc "));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns/element) | Batch scalar (ns/element) | Batch SIMD (ns/element) |"));
    let rows: Vec<_> = doc.lines().filter(|l| l.starts_with("| p_and_r_batch |")).collect();
    assert_eq!(rows.len(), 6);
    for kind in ["f32", "f64"] {
        for count in ["64", "1000", "100000"] {
            let prefix = format!("| p_and_r_batch | {kind} | {count} |");
            let found: Vec<_> = rows.iter().filter(|r| r.starts_with(&prefix)).collect();
            assert_eq!(found.len(), 1);
            let cells: Vec<_> = found[0].split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 8);
            for cell in &cells[4..7] {
                let timing: f64 = cell.parse().unwrap();
                assert!(timing.is_finite() && timing > 0.0);
            }
        }
    }
}

/// Given the README, when read, then it explains SIMD selection and identical bits.
#[test]
fn readme_simd_feature() {
    let doc = std::fs::read_to_string("README.md").unwrap();
    assert!(doc.contains("features = [\"simd\"]"));
    assert!(doc.contains("p_and_r_batch"));
    assert!(doc.contains("AVX2") && doc.contains("NEON"));
    assert!(doc.contains("same bits as the scalar function"));
    assert!(doc.contains("docs/benchmarks.md"));
}
