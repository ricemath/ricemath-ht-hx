//! Boundary tests aimed at mutants of `src/correction.rs` and `src/flow.rs`.
use ricemath_ht_hx::flow::counterflow_temperatures_at;
use ricemath_ht_hx::{Error, shell_tube_correction_factor as f};

const ONE_TWO_LIMIT: Error = Error::NoValue {
    reason: "P is at or above the largest P of the 1-2 exchanger",
};

/// One shell, `P < 1` and `P R < 1`, but `P` is above the 1-2 limit `2 / (1 + R + sqrt(1 + R^2))`
/// (about 0.586 at `R = 1`, 2/3 at `R = 0.5`). With one shell the error comes from the 1-2 limit
/// check, not from the multi-shell check, and the whole error value is compared.
#[test]
fn one_shell_above_the_one_two_limit_gives_the_one_two_error() {
    for (p, r) in [(0.9_f64, 1.0_f64), (0.75, 1.0), (0.8, 0.5), (0.95, 0.5)] {
        assert_eq!(f(p, r, 1), Err(ONE_TWO_LIMIT), "p={p} r={r}");
    }
    for (p, r) in [(0.9_f32, 1.0_f32), (0.75, 1.0), (0.8, 0.5), (0.95, 0.5)] {
        assert_eq!(f(p, r, 1), Err(ONE_TWO_LIMIT), "p={p} r={r}");
    }
}

/// Energy balance of a counterflow exchanger with `c_hot > c_cold` and `c_cold != 1`:
/// between `z = 0` and any `z`, the heat lost by the hot stream equals the heat gained by the
/// cold stream, `c_hot (h(0) - h(z)) = c_cold (c(0) - c(z))`. At `z = 0` the hot stream is at
/// its inlet and at `z = 1` the cold stream is at its inlet.
#[test]
fn counterflow_with_larger_hot_capacity_keeps_the_energy_balance() {
    let cases = [
        (100.0_f64, 20.0_f64, 4.0_f64, 2.0_f64, 2.0_f64),
        (100.0, 20.0, 3.0, 0.5, 1.0),
        (80.0, 10.0, 2.0, 0.25, 0.75),
    ];
    for (th, tc, ch, cc, ua) in cases {
        let [h0, c0] = counterflow_temperatures_at(th, tc, ch, cc, ua, 0.0).unwrap();
        let [_, c1] = counterflow_temperatures_at(th, tc, ch, cc, ua, 1.0).unwrap();
        let tol = 1e-12 * th;
        assert!(
            (h0 - th).abs() <= tol,
            "h(0)={h0} case={th},{tc},{ch},{cc},{ua}"
        );
        assert!(
            (c1 - tc).abs() <= tol,
            "c(1)={c1} case={th},{tc},{ch},{cc},{ua}"
        );
        for z in [0.0_f64, 0.25, 0.5, 0.75, 1.0] {
            let [hz, cz] = counterflow_temperatures_at(th, tc, ch, cc, ua, z).unwrap();
            let lost = ch * (h0 - hz);
            let gained = cc * (c0 - cz);
            assert!(
                (lost - gained).abs() <= 1e-12 * ch * th,
                "z={z} lost={lost} gained={gained}"
            );
        }
        assert!(c0 > tc && c0 < th, "c(0)={c0}");
    }
}

/// The same energy balance in `f32`.
#[test]
fn counterflow_with_larger_hot_capacity_keeps_the_energy_balance_f32() {
    let (th, tc, ch, cc, ua) = (100.0_f32, 20.0_f32, 4.0_f32, 2.0_f32, 2.0_f32);
    let [h0, c0] = counterflow_temperatures_at(th, tc, ch, cc, ua, 0.0).unwrap();
    for z in [0.25_f32, 0.5, 0.75, 1.0] {
        let [hz, cz] = counterflow_temperatures_at(th, tc, ch, cc, ua, z).unwrap();
        let lost = ch * (h0 - hz);
        let gained = cc * (c0 - cz);
        assert!(
            (lost - gained).abs() <= 1e-4 * ch * th,
            "z={z} lost={lost} gained={gained}"
        );
    }
}
