//! UA sizing and the NTU dispatcher: the rows of `tests/data/sizing.tsv` and `sizing_f32.tsv`
//! (route O and route X), and route P (the duty of `rate` from the sized UA).
use ricemath_ht_hx::rating::{ntu, rate, size_ua};
use ricemath_ht_hx::{Arrangement, Error, Float};

fn arrangement(code: &str) -> Arrangement {
    match code {
        "cf" => Arrangement::Counterflow,
        "pf" => Arrangement::ParallelFlow,
        "st1" => Arrangement::ShellTube { shell_passes: 1 },
        "st2" => Arrangement::ShellTube { shell_passes: 2 },
        "cu" => Arrangement::CrossflowUnmixed,
        "cmaxm" => Arrangement::CrossflowCmaxMixed,
        "cminm" => Arrangement::CrossflowCminMixed,
        "both" => Arrangement::CrossflowBothMixed,
        other => panic!("unknown arrangement {other}"),
    }
}

fn num<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}

/// Route P for `ntu`: the arrangement's own inverse, called directly.
fn direct<T: Float>(a: Arrangement, e: T, cr: T) -> Result<T, Error> {
    use ricemath_ht_hx::{crossflow_inverse, crossflow_mixed, flow_inverse, shell_tube};
    match a {
        Arrangement::Counterflow => flow_inverse::counterflow_ntu(e, cr),
        Arrangement::ParallelFlow => flow_inverse::parallel_flow_ntu(e, cr),
        Arrangement::ShellTube { shell_passes } => shell_tube::shell_tube_ntu(e, cr, shell_passes),
        Arrangement::CrossflowUnmixed => crossflow_inverse::crossflow_unmixed_ntu(e, cr),
        Arrangement::CrossflowCmaxMixed => crossflow_mixed::crossflow_cmax_mixed_ntu(e, cr),
        Arrangement::CrossflowCminMixed => crossflow_mixed::crossflow_cmin_mixed_ntu(e, cr),
        Arrangement::CrossflowBothMixed => Err(Error::InvalidInput {
            name: "arrangement",
            reason: "no inverse for crossflow with both fluids mixed",
        }),
        _ => panic!("arrangement without a test inverse"),
    }
}

fn check<T: Float>(text: &str) {
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<&str> = line.split('\t').collect();
        let a = arrangement(r[1]);
        let result = if r[0] == "ntu" {
            let (e, cr) = (num::<T>(r[2]), num::<T>(r[3]));
            let got = ntu(a, e, cr);
            assert_eq!(got, direct(a, e, cr), "{line}");
            got
        } else {
            size_ua(a, num(r[2]), num(r[3]), num(r[4]), num(r[5]), num(r[6]))
        };
        let error = result.as_ref().err().map(|e| match e {
            Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
            Error::NoValue { .. } => "NoValue".into(),
            other => panic!("{line}: {other:?}"),
        });
        assert_eq!(error.as_deref().unwrap_or("-"), r[8], "{line}");
        if let Ok(y) = result {
            let [o, scale, k, x] = [9, 10, 11, 12].map(|i| r[i].parse::<f64>().unwrap());
            let bound = k * T::EPSILON.to_f64() * scale;
            assert!((y.to_f64() - o).abs() <= bound, "{line}: {y:?}");
            assert!((y.to_f64() - x).abs() <= bound + (x - o).abs(), "{line}");
            if r[0] == "size_ua" {
                let duty = num::<T>(r[6]).to_f64();
                let (th, tc) = (num::<T>(r[2]), num::<T>(r[3]));
                let (ch, cc) = (num::<T>(r[4]), num::<T>(r[5]));
                let back = rate(a, th, tc, ch, cc, y).unwrap().duty.to_f64();
                let route_p = 4096.0 * T::EPSILON.to_f64() * duty.abs();
                assert!((back - duty).abs() <= route_p, "{line}: {back}");
            }
        }
    }
}

#[test]
fn rows_and_route_p() {
    check::<f64>(include_str!("data/sizing.tsv"));
    check::<f32>(include_str!("data/sizing_f32.tsv"));
}
