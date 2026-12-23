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
        "shell_j2_p" => shell_j2_p(x, y),
        "shell_j2_ntu1" => shell_j2_ntu1(x, y),
        "shell_j2_correction_factor" => shell_j2_correction_factor(x, y),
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
        if forward_only && (!c[0].ends_with("_p") || c[0].starts_with("shell_j2")) {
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

fn replay_j2<T: Float>(rel: f64) -> usize {
    let mut count = 0;
    for line in include_str!("data/shell_j_x.tsv")
        .lines()
        .filter(|l| l.starts_with("shell_j2_p\t"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let (a1, a2, o, k): (f64, f64, f64, f64) = (
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
        );
        if rel > 0.0 && k > 2000.0 {
            continue; // f32 rows only where the balances are well conditioned
        }
        let got = shell_j2_p(T::from_f64(a1), T::from_f64(a2))
            .unwrap()
            .to_f64();
        let bound = if rel > 0.0 {
            rel * o.abs().max(1e-2)
        } else {
            k * f64::EPSILON * o.abs().max(1e-3)
        };
        assert!((got - o).abs() <= bound, "{line}: got {got}");
        count += 1;
    }
    count
}

#[test]
fn given_j2_reference_rows_when_f64_replayed_then_within_bound() {
    assert!(replay_j2::<f64>(0.0) > 90);
}

#[test]
fn given_j2_reference_rows_when_f32_replayed_then_close() {
    assert!(replay_j2::<f32>(2e-3) > 60);
}

#[test]
fn given_j2_shell_when_r_is_zero_then_each_half_decays_by_exp_minus_ntu() {
    let p = shell_j2_p(1.5_f64, 0.0).unwrap();
    assert!((p - (1.0 - (-1.5_f64).exp())).abs() < 1e-13);
}

#[test]
fn given_j2_shell_when_inverted_then_ntu_and_factor_are_consistent() {
    for r in [0.25, 0.5, 1.0, 2.0] {
        for ntu in [0.1, 0.5, 1.0] {
            let p = shell_j2_p(ntu, r).unwrap();
            let back = shell_j2_ntu1(p, r).unwrap();
            assert!((back - ntu).abs() < 1e-8 * ntu.max(1.0), "{ntu} {r}");
            let f = shell_j2_correction_factor(p, r).unwrap();
            assert!(f > 0.0 && f <= 1.0 + 1e-12, "{ntu} {r} {f}");
        }
    }
    assert_eq!(shell_j2_correction_factor(0.0, 1.0).unwrap(), 1.0);
    assert_eq!(shell_j2_ntu1(0.0, 1.0).unwrap(), 0.0);
}

#[test]
fn given_j2_shell_when_p_is_above_peak_then_no_value_and_bad_input_is_named() {
    assert!(matches!(
        shell_j2_ntu1(0.9, 1.0),
        Err(Error::NoValue { .. })
    ));
    let name = |e: Result<f64, Error>| match e {
        Err(Error::InvalidInput { name, .. }) => name,
        other => panic!("{other:?}"),
    };
    assert_eq!(name(shell_j2_p(-1.0, 1.0)), "ntu1");
    assert_eq!(name(shell_j2_p(51.0, 1.0)), "ntu1");
    assert_eq!(name(shell_j2_p(1.0, -1.0)), "r");
    assert_eq!(name(shell_j2_ntu1(1.5, 1.0)), "p");
    assert_eq!(name(shell_j2_correction_factor(0.3, f64::NAN)), "r");
}

#[test]
fn given_j2_inverse_rows_when_replayed_then_within_bound() {
    let mut count = 0;
    for line in include_str!("data/shell_j_x.tsv")
        .lines()
        .filter(|l| l.starts_with("shell_j2_ntu1\t") || l.starts_with("shell_j2_correction"))
    {
        let c: Vec<&str> = line.split('\t').collect();
        let (a1, a2, o, k): (f64, f64, f64, f64) = (
            c[1].parse().unwrap(),
            c[2].parse().unwrap(),
            c[3].parse().unwrap(),
            c[4].parse().unwrap(),
        );
        let got = call(c[0], a1, a2).unwrap();
        assert!(
            (got - o).abs() <= k * f64::EPSILON * o.abs(),
            "{line}: got {got}"
        );
        count += 1;
    }
    assert!(count > 50);
}
