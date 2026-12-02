//! Reference replay and route P checks for the stream temperature profiles.
use ricemath_ht_hx::flow::{counterflow_temperatures_at, parallel_flow_temperatures_at};
use ricemath_ht_hx::{Arrangement, Error, Float, rating::rate};

fn run<T: Float>(text: &str) {
    let fns = [
        counterflow_temperatures_at::<T>,
        parallel_flow_temperatures_at::<T>,
    ];
    let pick = |name: &str| usize::from(name.starts_with("parallel"));
    let mut counts = [0; 2];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 14);
        let a = [1, 2, 3, 4, 5, 6].map(|i| T::from_f64(r[i].parse().unwrap()));
        let result = fns[pick(r[0])](a[0], a[1], a[2], a[3], a[4], a[5]);
        let error = match &result {
            Err(Error::InvalidInput { name, .. }) => format!("InvalidInput:{name}"),
            Ok(_) => "-".into(),
            other => panic!("{line}: {other:?}"),
        };
        assert_eq!(error, r[7], "{line}");
        if let Ok(y) = result {
            counts[pick(r[0])] += 1;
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
    // Route P: ends equal the rated outlets; hot falls; cold falls (counter) or rises (parallel).
    let [th, tc, slack] = [100.0, 20.0, 1e-3].map(T::from_f64);
    for (n, arr) in [Arrangement::Counterflow, Arrangement::ParallelFlow]
        .into_iter()
        .enumerate()
    {
        for [ch, cc] in [[1.0, 1.0], [1.0, 2.0], [2.0, 1.0]].map(|c| c.map(T::from_f64)) {
            for ua in [0.5, 3.0, 30.0].map(T::from_f64) {
                let r = rate(arr, th, tc, ch, cc, ua).unwrap();
                let at = |z: f64| fns[n](th, tc, ch, cc, ua, T::from_f64(z)).unwrap();
                let mut prev = at(0.0);
                for i in 1..=8 {
                    let p = at(f64::from(i) / 8.0);
                    assert!(p[0] + slack >= p[1] && p[0] <= prev[0] + slack, "{n} {i}");
                    let cold_ok = if n == 0 {
                        p[1] <= prev[1] + slack
                    } else {
                        p[1] + slack >= prev[1]
                    };
                    assert!(cold_ok, "{n} {i} cold");
                    prev = p;
                }
                assert!((prev[0] - r.t_hot_out).abs() <= slack, "{n} hot end");
                // Counterflow: the cold outlet is at z = 0 and the cold inlet at z = 1.
                let (end, cold) = if n == 0 {
                    (tc, at(0.0)[1])
                } else {
                    (r.t_cold_out, prev[1])
                };
                assert!((prev[1] - end).abs() <= slack, "{n} cold z=1");
                assert!((cold - r.t_cold_out).abs() <= slack, "{n} cold outlet");
            }
        }
        // Invalid z is reported after the earlier arguments, in rate's order.
        let ok = [100.0, 20.0, 1.0, 2.0, 1.0].map(T::from_f64);
        for z in [-0.1, 1.5, f64::NAN, f64::INFINITY].map(T::from_f64) {
            let e = fns[n](ok[0], ok[1], ok[2], ok[3], ok[4], z);
            assert!(matches!(e, Err(Error::InvalidInput { name: "z", .. })));
        }
        let e = fns[n](
            ok[0],
            ok[1],
            ok[2],
            ok[3],
            T::from_f64(-1.0),
            T::from_f64(2.0),
        );
        assert!(matches!(e, Err(Error::InvalidInput { name: "ua", .. })));
    }
}

#[test]
fn rows_route_p_and_errors() {
    run::<f64>(include_str!("data/flow_profiles.tsv"));
    run::<f32>(include_str!("data/flow_profiles_f32.tsv"));
}
