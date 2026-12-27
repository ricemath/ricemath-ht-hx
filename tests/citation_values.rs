//! Numeric checks for the register: each test computes the printed formula (or the starting
//! equation of a derivation) in plain `f64` and compares it with the crate.
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_both_mixed_effectiveness, crossflow_both_mixed_ntu, crossflow_both_mixed_peak,
    crossflow_cmax_mixed_effectiveness, crossflow_cmax_mixed_ntu,
    crossflow_cmin_mixed_effectiveness, crossflow_cmin_mixed_ntu,
};
use ricemath_ht_hx::flow::{counterflow_temperatures_at, parallel_flow_temperatures_at};
use ricemath_ht_hx::{
    crossflow_unmixed_effectiveness, shell_tube_correction_factor, shell_tube_effectiveness,
    shell_tube_max_p, shell_tube_ntu,
};

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * (1.0 + b.abs()), "{a} vs {b}");
}

/// Table 3.1 (A Heat Transfer Textbook, 6.00): the two one-stream-mixed crossflow relations.
#[test]
fn ahtt_table_3_1_crossflow_one_mixed() {
    let (ntu, r) = (1.7_f64, 0.6_f64);
    let cmin = 1.0 - (-(1.0 - (-ntu * r).exp()) / r).exp();
    let cmax = (1.0 - (-r * (1.0 - (-ntu).exp())).exp()) / r;
    close(
        crossflow_cmin_mixed_effectiveness(ntu, r).unwrap(),
        cmin,
        1e-13,
    );
    close(
        crossflow_cmax_mixed_effectiveness(ntu, r).unwrap(),
        cmax,
        1e-13,
    );
    let n_min = -(1.0 + r * (1.0 - cmin).ln()).ln() / r;
    let n_max = -(1.0 + (1.0 - r * cmax).ln() / r).ln();
    close(crossflow_cmin_mixed_ntu(cmin, r).unwrap(), n_min, 1e-12);
    close(crossflow_cmax_mixed_ntu(cmax, r).unwrap(), n_max, 1e-12);
    close(n_min, ntu, 1e-12);
    close(n_max, ntu, 1e-12);
}

/// Table 3.1: one shell with two tube passes, and N shells in series.
#[test]
fn ahtt_table_3_1_shell_tube() {
    let (ntu, r) = (2.0_f64, 0.5_f64);
    let s = (1.0 + r * r).sqrt();
    let one = |n1: f64| 2.0 / (1.0 + r + s * (1.0 / (n1 * s / 2.0).tanh()));
    close(
        shell_tube_effectiveness(ntu, r, 1).unwrap(),
        one(ntu),
        1e-13,
    );
    let e = one(ntu / 2.0);
    let rho = ((1.0 - e * r) / (1.0 - e)).powi(2);
    let eps = (rho - 1.0) / (rho - r);
    close(shell_tube_effectiveness(ntu, r, 2).unwrap(), eps, 1e-12);
    close(shell_tube_ntu(eps, r, 2).unwrap(), ntu, 1e-10);
    close(shell_tube_ntu(one(ntu), r, 1).unwrap(), ntu, 1e-10);
}

/// Derivation: F is the counterflow NTU over the arrangement NTU at the same P and R.
#[test]
fn shell_tube_f_and_max_p_follow_the_derivation() {
    let (ntu, r) = (1.3_f64, 0.7_f64);
    let p = shell_tube_effectiveness(ntu, r, 1).unwrap();
    let ntu_c = ((1.0 - p) / (1.0 - p * r)).ln() / (r - 1.0);
    close(
        shell_tube_correction_factor(p, r, 1).unwrap(),
        ntu_c / ntu,
        1e-11,
    );
    let s = (1.0 + r * r).sqrt();
    close(shell_tube_max_p(r, 1).unwrap(), 2.0 / (1.0 + r + s), 1e-14);
    let p1 = 2.0 / (1.0 + r + s);
    let rho = ((1.0 - p1 * r) / (1.0 - p1)).powi(2);
    close(
        shell_tube_max_p(r, 2).unwrap(),
        (rho - 1.0) / (rho - r),
        1e-12,
    );
}

/// Derivation: 1/eps = 1/(1 - e^-NTU) + R/(1 - e^-R NTU) - 1/NTU; the peak is a zero of d eps/d NTU.
#[test]
fn both_mixed_relation_and_peak() {
    let (ntu, r) = (1.1_f64, 0.8_f64);
    let f = |n: f64| 1.0 / (1.0 / (1.0 - (-n).exp()) + r / (1.0 - (-r * n).exp()) - 1.0 / n);
    close(
        crossflow_both_mixed_effectiveness(ntu, r).unwrap(),
        f(ntu),
        1e-12,
    );
    let [np, ep] = crossflow_both_mixed_peak(r).unwrap();
    let h = 1e-4;
    let slope = (f(np + h) - f(np - h)) / (2.0 * h);
    assert!(slope.abs() < 1e-6, "slope {slope}");
    close(ep, f(np), 1e-9);
    close(crossflow_both_mixed_ntu(f(ntu), r).unwrap(), ntu, 1e-8);
}

fn poisson(k: usize, x: f64) -> f64 {
    let mut w = (-x).exp();
    let mut j = 0.0_f64;
    for _ in 0..k {
        j += 1.0;
        w *= x / j;
    }
    w
}

fn gamma_p(k: usize, x: f64) -> f64 {
    1.0 - (0..k).map(|j| poisson(j, x)).sum::<f64>()
}

/// Derivation (unmixed crossflow): the series solves dT/dx = -(T - t) with T(0, y) = 1.
#[test]
fn unmixed_series_solves_the_starting_equations() {
    let big_t = |x: f64, y: f64| {
        1.0 - (0..200)
            .map(|k| poisson(k, y) * gamma_p(k + 1, x))
            .sum::<f64>()
    };
    let t =
        |x: f64, y: f64| big_t(x, y) - (0..200).map(|k| poisson(k, y) * poisson(k, x)).sum::<f64>();
    let (x, y, h) = (1.2_f64, 0.9_f64, 1e-5);
    let dx = (big_t(x + h, y) - big_t(x - h, y)) / (2.0 * h);
    close(dx, -(big_t(x, y) - t(x, y)), 1e-8);
    let dy = (t(x, y + h) - t(x, y - h)) / (2.0 * h);
    close(dy, big_t(x, y) - t(x, y), 1e-8);
    close(big_t(0.0, y), 1.0, 1e-14);
    close(t(x, 0.0), 0.0, 1e-14);
    let (ntu, r) = (1.5_f64, 0.75_f64);
    let c = r * ntu;
    let eps = (0..200)
        .map(|k| gamma_p(k + 1, ntu) * gamma_p(k + 1, c))
        .sum::<f64>()
        / c;
    close(crossflow_unmixed_effectiveness(ntu, r).unwrap(), eps, 1e-11);
}

/// Derivation (profiles): the heat up to z is the area integral of the stream difference.
#[test]
fn flow_profiles_follow_the_heat_balance() {
    let (thi, tci, ch, cc, ua, z) = (100.0_f64, 20.0_f64, 2.0_f64, 3.0_f64, 4.0_f64, 0.4_f64);
    let phi = |x: f64| {
        if x == 0.0 {
            1.0
        } else {
            (1.0 - (-x).exp()) / x
        }
    };
    let b = ua * (1.0 / ch + 1.0 / cc);
    let q = (thi - tci) * ua * z * phi(b * z);
    let [h, c] = parallel_flow_temperatures_at(thi, tci, ch, cc, ua, z).unwrap();
    close(h, thi - q / ch, 1e-13);
    close(c, tci + q / cc, 1e-13);
    // counterflow, a >= 0 (Ch < Cc gives a > 0): the difference at the hot inlet is Thi - Tco
    let [ch2, cc2] = [2.0_f64, 3.0_f64];
    let a = ua * (1.0 / ch2 - 1.0 / cc2);
    assert!(a > 0.0);
    let tco = counterflow_temperatures_at(thi, tci, ch2, cc2, ua, 0.0).unwrap()[1];
    let q2 = (thi - tco) * ua * z * phi(a * z);
    let [h2, c2] = counterflow_temperatures_at(thi, tci, ch2, cc2, ua, z).unwrap();
    close(h2, thi - q2 / ch2, 1e-12);
    close(c2, tco - q2 / cc2, 1e-12);
}
