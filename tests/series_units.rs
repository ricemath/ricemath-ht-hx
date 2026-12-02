//! Reference replay and identities for equal units in series.
use ricemath_ht_hx::shell_tube::{
    series_counterflow_effectiveness, series_counterflow_unit_effectiveness,
    series_parallel_effectiveness, series_parallel_unit_effectiveness,
};

#[test]
fn series_identity() {
    assert_eq!(series_counterflow_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
    assert_eq!(
        series_counterflow_unit_effectiveness(0.5_f64, 0.5, 1),
        Ok(0.5)
    );
    assert_eq!(series_parallel_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
    assert_eq!(series_parallel_unit_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
}

use ricemath_ht_hx::shell_tube::shell_tube_effectiveness;
use ricemath_ht_hx::{Error, Float, counterflow_effectiveness, parallel_flow_effectiveness};

fn evaluate<T: Float>(name: &str, x: T, cr: T, n: u32) -> Result<T, Error> {
    match name {
        "series_counterflow_effectiveness" => series_counterflow_effectiveness(x, cr, n),
        "series_counterflow_unit_effectiveness" => series_counterflow_unit_effectiveness(x, cr, n),
        "series_parallel_effectiveness" => series_parallel_effectiveness(x, cr, n),
        "series_parallel_unit_effectiveness" => series_parallel_unit_effectiveness(x, cr, n),
        _ => panic!("unknown function {name}"),
    }
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 4];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 13);
        let x = T::from_f64(r[2].parse().unwrap());
        let cr = T::from_f64(r[3].parse().unwrap());
        let result = evaluate(r[0], x, cr, r[4].parse().unwrap());
        let kind = usize::from(r[0].contains("parallel")) * 2
            + usize::from(r[0].contains("unit_effectiveness"));
        counts[kind] += 1;
        let error = match &result {
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
            Err(Error::NoValue { .. }) => "NoValue".into(),
            Ok(_) => "-".into(),
            other => panic!("{line}: {other:?}"),
        };
        assert_eq!(error, r[8], "{line}");
        if let Ok(y) = result {
            let [o, scale, k, x] = [9, 10, 11, 12].map(|i| r[i].parse::<f64>().unwrap());
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?}");
            assert!((y.to_f64() - x).abs() <= bound + (x - o).abs(), "{line}");
        }
    }
    assert_eq!(counts, [197; 4]);
}

fn close<T: Float>(x: T, y: T) {
    assert!(
        (x - y).abs() <= T::from_f64(256.0) * T::EPSILON * y.abs(),
        "{x} != {y}"
    );
}

fn identities<T: Float>() {
    for n in [1, 2, 3, 4, 8, 32] {
        let count = T::from_f64(f64::from(n));
        for cr in [0.0, 0.5, 1.0 - 2.0_f64.powi(-20), 1.0].map(T::from_f64) {
            for ntu in [1e-6, 0.1, 1.0, 3.0].map(T::from_f64) {
                let shell = shell_tube_effectiveness(ntu, cr, 1).unwrap();
                close(
                    series_counterflow_effectiveness(shell, cr, n).unwrap(),
                    shell_tube_effectiveness(count * ntu, cr, n).unwrap(),
                );
                let cf = counterflow_effectiveness(ntu / count, cr).unwrap();
                let pf = parallel_flow_effectiveness(ntu / count, cr).unwrap();
                let combined_cf = series_counterflow_effectiveness(cf, cr, n).unwrap();
                let combined_pf = series_parallel_effectiveness(pf, cr, n).unwrap();
                close(combined_cf, counterflow_effectiveness(ntu, cr).unwrap());
                close(combined_pf, parallel_flow_effectiveness(ntu, cr).unwrap());
                close(
                    series_counterflow_unit_effectiveness(combined_cf, cr, n).unwrap(),
                    cf,
                );
                close(
                    series_parallel_unit_effectiveness(combined_pf, cr, n).unwrap(),
                    pf,
                );
            }
        }
    }
    for name in [
        "series_counterflow_effectiveness",
        "series_counterflow_unit_effectiveness",
        "series_parallel_effectiveness",
        "series_parallel_unit_effectiveness",
    ] {
        assert_eq!(evaluate(name, T::ZERO, T::ONE, u32::MAX), Ok(T::ZERO));
        for x in [T::NAN, T::MAX, -T::ONE] {
            assert!(matches!(
                evaluate(name, x, -T::ONE, 0),
                Err(Error::InvalidInput {
                    name: "effectiveness",
                    ..
                })
            ));
        }
        for cr in [T::NAN, T::MAX, -T::ONE] {
            assert!(matches!(
                evaluate(name, T::HALF, cr, 0),
                Err(Error::InvalidInput { name: "cr", .. })
            ));
        }
        if name.contains("parallel") {
            for cr in [T::ZERO, T::HALF, T::ONE] {
                assert!(matches!(
                    evaluate(name, T::ONE / (T::ONE + cr), cr, 1),
                    Err(Error::NoValue { .. })
                ));
            }
        } else {
            assert_eq!(evaluate(name, T::ONE, T::ONE, u32::MAX), Ok(T::ONE));
        }
    }
}

#[test]
fn rows_and_route_p_f64() {
    replay::<f64>(include_str!("data/series_units.tsv"));
    identities::<f64>();
}

#[test]
fn rows_and_route_p_f32() {
    replay::<f32>(include_str!("data/series_units_f32.tsv"));
    identities::<f32>();
}
