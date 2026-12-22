//! Checks the TEMA F shell against rows from the ODE reference generator (tools/oracle).

use ricemath_ht_hx::shell_f_h::{shell_f_correction_factor, shell_f_ntu1, shell_f_p};
use ricemath_ht_hx::{Error, Float, counterflow_effectiveness};

fn replay<T: Float>(data: &str, tol32: bool) -> usize {
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let (a1, a2, o, k): (f64, f64, f64, f64) = (
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
        );
        let (x, y) = (T::from_f64(a1), T::from_f64(a2));
        let got = match c[0] {
            "shell_f_p" => shell_f_p(x, y),
            "shell_f_ntu1" => shell_f_ntu1(x, y),
            "shell_f_correction_factor" => shell_f_correction_factor(x, y),
            other => panic!("unknown function {other}"),
        }
        .unwrap()
        .to_f64();
        let bound = if tol32 {
            1e-3 * o.abs().max(1e-6)
        } else {
            k * f64::EPSILON * o.abs()
        };
        assert!((got - o).abs() <= bound, "{line}: got {got}");
        count += 1;
    }
    count
}

#[test]
fn given_ode_rows_when_f64_replayed_then_within_bound() {
    assert!(replay::<f64>(include_str!("data/shell_f_h.tsv"), false) > 100);
}

#[test]
fn given_ode_rows_when_f32_replayed_then_close() {
    // f32 only for the forward rows: the inverse of a rounded p is ill-conditioned.
    let data: String = include_str!("data/shell_f_h.tsv")
        .lines()
        .filter(|l| l.starts_with("shell_f_p") || l.starts_with('#'))
        .map(|l| format!("{l}\n"))
        .collect();
    assert!(replay::<f32>(&data, true) > 50);
}

#[test]
fn given_f_shell_when_compared_with_counterflow_then_equal_for_r_up_to_one() {
    for ntu in [0.1, 1.0, 4.0] {
        for r in [0.0, 0.5, 1.0] {
            let a = shell_f_p(ntu, r).unwrap();
            let b = counterflow_effectiveness(ntu, r).unwrap();
            assert!((a - b).abs() <= 1e-14, "{ntu} {r}");
        }
    }
}

#[test]
fn given_invalid_arguments_when_called_then_named_error() {
    let name = |e: Result<f64, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(shell_f_p(-1.0, 1.0)), "ntu1");
    assert_eq!(name(shell_f_p(f64::NAN, 1.0)), "ntu1");
    assert_eq!(name(shell_f_p(1.0, -0.5)), "r");
    assert_eq!(name(shell_f_ntu1(1.5, 1.0)), "p");
    assert_eq!(name(shell_f_ntu1(0.5, f64::INFINITY)), "r");
    assert_eq!(name(shell_f_correction_factor(-0.1, 1.0)), "p");
    assert_eq!(name(shell_f_correction_factor(0.1, -1.0)), "r");
    assert!(matches!(shell_f_ntu1(1.0, 0.5), Err(Error::NoValue { .. })));
    assert!(matches!(shell_f_ntu1(0.6, 2.0), Err(Error::NoValue { .. })));
}
