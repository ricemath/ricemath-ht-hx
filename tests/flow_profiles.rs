//! Reference replay and route P checks for the stream temperature profiles.
use ricemath_ht_hx::flow::{counterflow_temperatures_at, parallel_flow_temperatures_at};
use ricemath_ht_hx::{Arrangement, Error, Float, rating::rate};

fn evaluate<T: Float>(name: &str, a: [T; 6]) -> Result<[T; 2], Error> {
    let f = match name {
        "counterflow_temperatures_at" => counterflow_temperatures_at,
        "parallel_flow_temperatures_at" => parallel_flow_temperatures_at,
        _ => panic!("unknown function {name}"),
    };
    f(a[0], a[1], a[2], a[3], a[4], a[5])
}

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 14);
        let a = [1, 2, 3, 4, 5, 6].map(|i| T::from_f64(r[i].parse().unwrap()));
        let result = evaluate(r[0], a);
        let error = match &result {
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
            Ok(_) => "-".into(),
            other => panic!("{line}: {other:?}"),
        };
        assert_eq!(error, r[7], "{line}");
        if let Ok(y) = result {
            counts[usize::from(r[0].starts_with("parallel"))] += 1;
            let [oh, oc, scale, k, xh, xc] =
                [8, 9, 10, 11, 12, 13].map(|i| r[i].parse::<f64>().unwrap());
            let bound = k * T::EPSILON.to_f64() * scale;
            for (v, o, x) in [(y[0], oh, xh), (y[1], oc, xc)] {
                assert!((v.to_f64() - o).abs() <= bound, "{line}: {v:?}");
                assert!((v.to_f64() - x).abs() <= bound + (x - o).abs(), "{line}");
            }
        }
    }
    assert_eq!(counts, [64, 64]);
}

fn route_p<T: Float>() {
    let [th, tc] = [100.0, 20.0].map(T::from_f64);
    let slack = T::from_f64(1e-3);
    for (arr, name) in [
        (Arrangement::Counterflow, "counterflow_temperatures_at"),
        (Arrangement::ParallelFlow, "parallel_flow_temperatures_at"),
    ] {
        for c in [(1.0, 1.0), (1.0, 2.0), (2.0, 1.0)] {
            let [ch, cc] = [c.0, c.1].map(T::from_f64);
            for ua in [0.5, 3.0, 30.0].map(T::from_f64) {
                let r = rate(arr, th, tc, ch, cc, ua).unwrap();
                let mut prev: Option<[T; 2]> = None;
                for i in 0..=8 {
                    let z = T::from_f64(f64::from(i) / 8.0);
                    let p = evaluate(name, [th, tc, ch, cc, ua, z]).unwrap();
                    assert!(p[0] + slack >= p[1], "{name} {c:?} {i}");
                    if let Some(q) = prev {
                        assert!(p[0] <= q[0] + slack, "hot falls");
                        if arr == Arrangement::Counterflow {
                            assert!(p[1] <= q[1] + slack, "cold falls");
                        } else {
                            assert!(p[1] + slack >= q[1], "cold rises");
                        }
                    }
                    prev = Some(p);
                }
                let end = prev.unwrap();
                assert!((end[0] - r.t_hot_out).abs() <= slack, "{name} hot end");
                let cold = if arr == Arrangement::Counterflow {
                    // The cold outlet is at z = 0 and the cold inlet at z = 1.
                    assert!((end[1] - tc).abs() <= slack, "{name} cold inlet");
                    evaluate(name, [th, tc, ch, cc, ua, T::ZERO]).unwrap()[1]
                } else {
                    end[1]
                };
                assert!((cold - r.t_cold_out).abs() <= slack, "{name} cold end");
            }
        }
    }
}

fn z_errors<T: Float>() {
    for name in [
        "counterflow_temperatures_at",
        "parallel_flow_temperatures_at",
    ] {
        let ok = [100.0, 20.0, 1.0, 2.0, 1.0].map(T::from_f64);
        for z in [-0.1, 1.5, f64::NAN, f64::INFINITY] {
            let a = [ok[0], ok[1], ok[2], ok[3], ok[4], T::from_f64(z)];
            assert!(matches!(
                evaluate(name, a),
                Err(Error::InvalidInput { name: "z", .. })
            ));
        }
        // An earlier invalid argument is reported first.
        let a = [
            ok[0],
            ok[1],
            ok[2],
            ok[3],
            T::from_f64(-1.0),
            T::from_f64(2.0),
        ];
        assert!(matches!(
            evaluate(name, a),
            Err(Error::InvalidInput { name: "ua", .. })
        ));
    }
}

#[test]
fn rows_and_route_p_f64() {
    replay::<f64>(include_str!("data/flow_profiles.tsv"));
    route_p::<f64>();
    z_errors::<f64>();
}

#[test]
fn rows_and_route_p_f32() {
    replay::<f32>(include_str!("data/flow_profiles_f32.tsv"));
    route_p::<f32>();
    z_errors::<f32>();
}
