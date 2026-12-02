//! Reference replay and route P checks for the stream temperature profiles.
use ricemath_ht_hx::flow::{counterflow_temperatures_at, parallel_flow_temperatures_at};
use ricemath_ht_hx::{Arrangement, Float, rating::rate};

fn run<T: Float>(text: &str) {
    let fns = [
        counterflow_temperatures_at::<T>,
        parallel_flow_temperatures_at::<T>,
    ];
    let mut counts = [0; 2];
    for line in text.lines().skip(2) {
        let r: Vec<_> = line.split('\t').collect();
        assert_eq!(r.len(), 14);
        let f = usize::from(r[0].starts_with("parallel"));
        let a = [1, 2, 3, 4, 5, 6].map(|i| T::from_f64(r[i].parse().unwrap()));
        let result = fns[f](a[0], a[1], a[2], a[3], a[4], a[5]);
        assert_eq!(r[7] == "-", result.is_ok(), "{line}");
        let Ok(y) = result else {
            let want = format!("name: \"{}\"", &r[7][13..]);
            assert!(format!("{result:?}").contains(&want), "{line}");
            continue;
        };
        counts[f] += 1;
        let [oh, oc, scale, k, xh, xc] =
            [8, 9, 10, 11, 12, 13].map(|i| r[i].parse::<f64>().unwrap());
        let bound = k * T::EPSILON.to_f64() * scale;
        for (v, o, x) in [(y[0], oh, xh), (y[1], oc, xc)] {
            assert!((v.to_f64() - o).abs() <= bound, "{line}: {v:?}");
            assert!((v.to_f64() - x).abs() <= bound + (x - o).abs(), "{line}");
        }
    }
    assert_eq!(counts, [64, 64]);
    // Invalid z and rate's argument order are rows of the data. Route P: ends equal the rated outlets; hot falls; cold falls (counter) or rises (parallel).
    let [th, tc, slack] = [100.0, 20.0, 1e-3].map(T::from_f64);
    for n in 0..2 {
        let arr = [Arrangement::Counterflow, Arrangement::ParallelFlow][n];
        for [ch, cc] in [[1.0, 1.0], [1.0, 2.0], [2.0, 1.0]].map(|c| c.map(T::from_f64)) {
            for ua in [0.5, 3.0, 30.0].map(T::from_f64) {
                let r = rate(arr, th, tc, ch, cc, ua).unwrap();
                let at = |z: f64| fns[n](th, tc, ch, cc, ua, T::from_f64(z)).unwrap();
                let mut prev = at(0.0);
                let sign = T::from_f64([1.0, -1.0][n]);
                for i in 1..=8 {
                    let p = at(f64::from(i) / 8.0);
                    assert!(p[0] + slack >= p[1] && p[0] <= prev[0] + slack, "{n} {i}");
                    assert!((p[1] - prev[1]) * sign <= slack, "{n} {i} cold");
                    prev = p;
                }
                // The cold inlet is at z = 1 in counterflow and z = 0 in parallel flow.
                let (inlet, outlet) = ([1.0, 0.0][n], [0.0, 1.0][n]);
                assert!((prev[0] - r.t_hot_out).abs() <= slack, "{n} hot end");
                assert!((at(inlet)[1] - tc).abs() <= slack, "{n} cold inlet");
                assert!(
                    (at(outlet)[1] - r.t_cold_out).abs() <= slack,
                    "{n} cold outlet"
                );
            }
        }
    }
}

#[test]
fn rows_route_p_and_errors() {
    run::<f64>(include_str!("data/flow_profiles.tsv"));
    run::<f32>(include_str!("data/flow_profiles_f32.tsv"));
}
