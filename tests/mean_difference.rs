//! Temperature-derived P/R, corrected mean difference, and UA validation.
use ricemath_ht_hx::lmtd::{mean_temperature_difference, p_and_r, ua_from_temperatures};
use ricemath_ht_hx::{Arrangement, Error, Float, rate};

#[test]
fn equal_capacity_temperatures() {
    assert_eq!(p_and_r(20.0_f64, 40.0, 100.0, 80.0), Ok([0.25, 1.0]));
    assert_eq!(
        mean_temperature_difference(Arrangement::Counterflow, 100.0_f64, 80.0, 20.0, 40.0),
        Ok(60.0)
    );
    assert_eq!(
        ua_from_temperatures(Arrangement::Counterflow, 100.0_f64, 80.0, 20.0, 40.0, 120.0),
        Ok(2.0)
    );
}

fn arrangement(code: &str) -> Arrangement {
    match code {
        "cf" => Arrangement::Counterflow,
        "pf" => Arrangement::ParallelFlow,
        "st0" => Arrangement::ShellTube { shell_passes: 0 },
        "st1" => Arrangement::ShellTube { shell_passes: 1 },
        "st2" => Arrangement::ShellTube { shell_passes: 2 },
        "st4" => Arrangement::ShellTube { shell_passes: 4 },
        "cu" => Arrangement::CrossflowUnmixed,
        "cmaxm" => Arrangement::CrossflowCmaxMixed,
        "cminm" => Arrangement::CrossflowCminMixed,
        "both" => Arrangement::CrossflowBothMixed,
        _ => panic!("unknown arrangement: {code}"),
    }
}

fn replay<T: Float>(text: &str) {
    let (mut good, mut bad) = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 13);
        let [a, b, c, d, q] = [2, 3, 4, 5, 6].map(|i| T::from_f64(f[i].parse().unwrap()));
        let result = match f[0] {
            "p_and_r" => p_and_r(a, b, c, d).map(|v| v[f[7].parse::<usize>().unwrap()]),
            "mean_temperature_difference" => {
                mean_temperature_difference(arrangement(f[1]), a, b, c, d)
            }
            "ua_from_temperatures" => ua_from_temperatures(arrangement(f[1]), a, b, c, d, q),
            _ => panic!("unknown function: {}", f[0]),
        };
        let error = result.as_ref().err().map(|e| match e {
            Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
            Error::NoValue { .. } => "NoValue".into(),
            _ => panic!("unexpected error: {e:?}"),
        });
        assert_eq!(error.as_deref().unwrap_or("-"), f[8], "{line}");
        if let Ok(y) = result {
            good += 1;
            let [o, scale, k, x] = [9, 10, 11, 12].map(|i| f[i].parse::<f64>().unwrap());
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?}");
            assert!((x - o).abs() <= 1e-6 * scale, "route X: {line}");
            assert!(
                (y.to_f64() - x).abs() <= bound + (x - o).abs(),
                "route X: {line}"
            );
        } else {
            bad += 1;
        }
    }
    assert_eq!((good, bad), (480, 29));
}

fn round_trip<T: Float>() {
    for code in ["cf", "pf", "st1", "st2", "st4", "cu", "cmaxm", "cminm"] {
        for (ch, cc) in [(2.0, 4.0), (4.0, 2.0), (2.0, 2.0)] {
            for ntu in [0.1, 0.5, 1.0, 3.0, 5.0] {
                let (a, thi, tci, ua) = (
                    arrangement(code),
                    T::from_f64(100.0),
                    T::from_f64(20.0),
                    T::from_f64(2.0 * ntu),
                );
                let rated = rate(a, thi, tci, T::from_f64(ch), T::from_f64(cc), ua).unwrap();
                let got = ua_from_temperatures(
                    a,
                    thi,
                    rated.t_hot_out,
                    tci,
                    rated.t_cold_out,
                    rated.duty,
                )
                .unwrap();
                let bound = 4096.0 * T::EPSILON.to_f64();
                assert!(
                    (got / ua - T::ONE).abs().to_f64() <= bound,
                    "{code} {ntu}: {got:?}"
                );
                let [p, r] = p_and_r(tci, rated.t_cold_out, thi, rated.t_hot_out).unwrap();
                let [other_p, other_r] =
                    p_and_r(thi, rated.t_hot_out, tci, rated.t_cold_out).unwrap();
                assert!((p * r - other_p).abs().to_f64() <= bound);
                assert!((r * other_r - T::ONE).abs().to_f64() <= bound);
                assert_eq!(
                    ua_from_temperatures(a, thi, rated.t_hot_out, tci, rated.t_cold_out, T::ZERO),
                    Ok(T::ZERO)
                );
            }
        }
    }
}

#[test]
fn replay_f64_and_f32() {
    replay::<f64>(include_str!("data/mean_difference.tsv"));
    replay::<f32>(include_str!("data/mean_difference_f32.tsv"));
}

#[test]
fn route_p_f64_and_f32() {
    round_trip::<f64>();
    round_trip::<f32>();
}
