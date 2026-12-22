//! Checks the TEMA J and X shells against rows from the reference generator (tools/oracle).

use ricemath_ht_hx::shell_j_x::*;
use ricemath_ht_hx::{Error, Float, crossflow_unmixed_effectiveness};

fn call<T: Float>(name: &str, x: T, y: T) -> Result<T, Error> {
    match name {
        "shell_j_p" => shell_j_p(x, y),
        "shell_j_ntu1" => shell_j_ntu1(x, y),
        "shell_j_correction_factor" => shell_j_correction_factor(x, y),
        "shell_x_p" => shell_x_p(x, y),
        "shell_x_ntu1" => shell_x_ntu1(x, y),
        "shell_x_correction_factor" => shell_x_correction_factor(x, y),
        other => panic!("unknown function {other}"),
    }
}

fn replay<T: Float>(data: &str, forward_only: bool) -> usize {
    let mut count = 0;
    for line in data
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        if forward_only && !c[0].ends_with("_p") {
            continue;
        }
        let (a1, a2, o, k): (f64, f64, f64, f64) = (
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
        );
        let got = call(c[0], T::from_f64(a1), T::from_f64(a2))
            .unwrap()
            .to_f64();
        let bound = if forward_only {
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
fn given_reference_rows_when_f64_replayed_then_within_bound() {
    assert!(replay::<f64>(include_str!("data/shell_j_x.tsv"), false) > 200);
}

#[test]
fn given_reference_rows_when_f32_replayed_then_close() {
    assert!(replay::<f32>(include_str!("data/shell_j_x.tsv"), true) > 100);
}

#[test]
fn given_x_shell_when_compared_with_crossflow_then_same_function() {
    for (ntu, r) in [(0.5, 0.5), (2.0, 1.0), (3.0, 0.25)] {
        let a = shell_x_p(ntu, r).unwrap();
        assert_eq!(a, crossflow_unmixed_effectiveness(ntu, r).unwrap());
    }
    // r > 1: the tube fluid is Cmin; P = eps(ntu1 r, 1/r) / r
    let a = shell_x_p(1.0, 2.0).unwrap();
    let b = crossflow_unmixed_effectiveness(2.0, 0.5).unwrap() / 2.0;
    assert_eq!(a, b);
}

#[test]
fn given_j_shell_when_ntu_grows_then_p_rises_and_stays_below_largest() {
    for r in [0.0, 0.5, 1.0, 2.0, 3.0] {
        let largest = if r < 2.0 { 2.0 / (2.0 + r) } else { 1.0 / r };
        let mut last = 0.0;
        for ntu in [0.01, 0.1, 0.5, 1.0, 2.0, 5.0, 20.0] {
            let p = shell_j_p(ntu, r).unwrap();
            assert!(p > last && p <= largest + 1e-15, "{ntu} {r}");
            last = p;
        }
    }
}

#[test]
fn given_invalid_arguments_when_called_then_named_error() {
    let name = |e: Result<f64, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(shell_j_p(-1.0, 1.0)), "ntu1");
    assert_eq!(name(shell_j_p(1.0, f64::NAN)), "r");
    assert_eq!(name(shell_x_p(f64::INFINITY, 1.0)), "ntu1");
    assert_eq!(name(shell_x_p(1.0, -1.0)), "r");
    for f in [
        shell_j_ntu1,
        shell_j_correction_factor,
        shell_x_ntu1,
        shell_x_correction_factor,
    ] {
        assert_eq!(name(f(1.5, 1.0)), "p");
        assert_eq!(name(f(0.5, -1.0)), "r");
    }
    assert!(matches!(shell_j_ntu1(0.7, 1.0), Err(Error::NoValue { .. })));
    assert!(matches!(shell_x_ntu1(0.6, 2.0), Err(Error::NoValue { .. })));
}
