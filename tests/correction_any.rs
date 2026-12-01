//! Replay of the LMTD correction factor of any arrangement (route O and X) and route P.
use ricemath_ht_hx::correction::Arrangement;
use ricemath_ht_hx::correction::{correction_factor, shell_tube_correction_factor};
use ricemath_ht_hx::lmtd::{counterflow_lmtd, parallel_flow_lmtd};
use ricemath_ht_hx::{Error, Float};

fn arrangement(code: &str) -> Arrangement {
    match code {
        "Counterflow" => Arrangement::Counterflow,
        "ParallelFlow" => Arrangement::ParallelFlow,
        "CrossflowUnmixed" => Arrangement::CrossflowUnmixed,
        "CrossflowCmaxMixed" => Arrangement::CrossflowCmaxMixed,
        "CrossflowCminMixed" => Arrangement::CrossflowCminMixed,
        _ => Arrangement::CrossflowBothMixed,
    }
}

fn check<T: Float>(text: &str) {
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let p = T::from_f64(f[2].parse().unwrap());
        let r = T::from_f64(f[3].parse().unwrap());
        let result = correction_factor(arrangement(f[1]), p, r);
        let error = result.as_ref().err().map(|e| match e {
            Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
            Error::NoValue { .. } => "NoValue".into(),
            _ => panic!("{line}: {e:?}"),
        });
        assert_eq!(error.as_deref().unwrap_or("-"), f[4], "{line}");
        if let Ok(y) = result {
            let [o, scale, k, x] = [5, 7, 8, 9].map(|i| f[i].parse::<f64>().unwrap());
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?}");
            assert!((y.to_f64() - x).abs() <= bound + (x - o).abs(), "{line}");
        }
    }
}

/// Route P: parallel flow F equals `parallel_flow_lmtd` / `counterflow_lmtd` of the same end
/// temperatures (stream 1 hot, 1 to 0, inlet of stream 2 at 0); F is in (0, 1] and falls
/// with P; the shell-and-tube F is the shell-and-tube function bit for bit.
#[test]
fn route_p() {
    let (th, tc) = (1.0_f64, 0.0_f64);
    for r in [0.25_f64, 0.5, 1.0, 2.0, 4.0] {
        let mut last = f64::INFINITY;
        for i in 1..=20 {
            let p = 0.01 * f64::from(i);
            if p * r >= 1.0 {
                continue;
            }
            let tho = th - p * (th - tc);
            let tco = tc + r * p * (th - tc);
            if tho <= tco {
                continue;
            }
            let f = parallel_flow_lmtd(th, tho, tc, tco).unwrap()
                / counterflow_lmtd(th, tho, tc, tco).unwrap();
            let got = correction_factor(Arrangement::ParallelFlow, p, r).unwrap();
            assert!((f - got).abs() <= 1e-10, "p {p} r {r}: {f} {got}");
            assert!(f > 0.0 && f <= 1.0);
            assert!(f <= last, "F must fall with P");
            last = f;
            let shell = Arrangement::ShellTube { shell_passes: 2 };
            assert_eq!(
                correction_factor(shell, p, r),
                shell_tube_correction_factor(p, r, 2)
            );
        }
    }
}

#[test]
fn replay_and_route_p() {
    check::<f64>(include_str!("data/correction_any.tsv"));
    check::<f32>(include_str!("data/correction_any_f32.tsv"));
    route_p();
}
