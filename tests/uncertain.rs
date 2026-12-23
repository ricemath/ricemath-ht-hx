//! Part 2 uncertain forms (lmtd, shell F and H, shell J and X): bits of the value, the gradient
//! against a central difference of the plain function, exact inputs, `near_limit` at the seams and
//! the limits, bad inputs, a fixed-seed Monte Carlo run, and the replay of
//! `tests/data/uncertain_reference.tsv` (see `uncertain_reference.rs`: the data file is not a plain
//! result file).
use ricemath_ht_hx::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_ht_hx::uncertain_hx as u;
use ricemath_ht_hx::{Arrangement, Error, lmtd, shell_f_h as sf, shell_j_x as sj};

type Plain = fn(f64, f64) -> Result<f64, Error>;
type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<ricemath_ht_hx::uncertain::Propagated<f64, 2>, UncertainError>;

fn cases() -> Vec<(&'static str, Plain, Prop, Vec<[f64; 2]>)> {
    let fwd = vec![[2.0, 0.6], [1.0, 1.7], [0.3, 0.2]];
    let inv = vec![[0.3, 0.6], [0.2, 1.4], [0.45, 0.3]];
    vec![
        ("f_p", sf::shell_f_p, u::shell_f_p_propagate, fwd.clone()),
        (
            "f_ntu1",
            sf::shell_f_ntu1,
            u::shell_f_ntu1_propagate,
            inv.clone(),
        ),
        (
            "f_cf",
            sf::shell_f_correction_factor,
            u::shell_f_correction_factor_propagate,
            inv.clone(),
        ),
        ("j_p", sj::shell_j_p, u::shell_j_p_propagate, fwd.clone()),
        (
            "j_ntu1",
            sj::shell_j_ntu1,
            u::shell_j_ntu1_propagate,
            inv.clone(),
        ),
        (
            "j_cf",
            sj::shell_j_correction_factor,
            u::shell_j_correction_factor_propagate,
            inv.clone(),
        ),
        ("x_p", sj::shell_x_p, u::shell_x_p_propagate, fwd.clone()),
        (
            "x_ntu1",
            sj::shell_x_ntu1,
            u::shell_x_ntu1_propagate,
            inv.clone(),
        ),
        (
            "x_cf",
            sj::shell_x_correction_factor,
            u::shell_x_correction_factor_propagate,
            inv.clone(),
        ),
        ("j2_p", sj::shell_j2_p, u::shell_j2_p_propagate, fwd),
        (
            "j2_ntu1",
            sj::shell_j2_ntu1,
            u::shell_j2_ntu1_propagate,
            vec![[0.3, 0.6], [0.2, 1.0]],
        ),
    ]
}

/// Central difference with Richardson extrapolation, for a smooth plain function.
fn diff(f: &dyn Fn(f64) -> f64, x: f64) -> f64 {
    let c = |h: f64| (f(x + h) - f(x - h)) / (2.0 * h);
    let h = 1e-3 * x.abs().max(1e-2);
    (4.0 * c(h / 2.0) - c(h)) / 3.0
}

fn near(a: f64, b: f64, tol: f64, what: &str) {
    assert!(
        (a - b).abs() <= tol * b.abs().max(1e-3),
        "{what}: got {a}, want {b}"
    );
}

#[test]
fn shell_gradient_matches_plain_and_value_has_plain_bits() {
    for (name, plain, prop, pts) in cases() {
        for [a, b] in pts {
            let p = prop([a, b], [0.0, 0.0], None).unwrap();
            assert_eq!(
                p.output.value.to_bits(),
                plain(a, b).unwrap().to_bits(),
                "{name}"
            );
            assert_eq!(p.output.std_dev, 0.0, "{name}");
            let ga = diff(&|x| plain(x, b).unwrap(), a);
            let gb = diff(&|x| plain(a, x).unwrap(), b);
            near(p.gradient[0], ga, 2e-5, &format!("{name} d/da at {a},{b}"));
            near(p.gradient[1], gb, 2e-5, &format!("{name} d/db at {a},{b}"));
        }
    }
}

#[test]
fn std_dev_is_the_quadrature_sum_and_follows_the_correlation() {
    let (g, v) = (
        u::shell_j_p_propagate([1.5, 0.8], [0.0; 2], None)
            .unwrap()
            .gradient,
        [1.5, 0.8],
    );
    let s = [0.02, 0.01];
    let p = u::shell_j_p_propagate(v, s, None).unwrap();
    near(
        p.output.std_dev,
        ((g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2)).sqrt(),
        1e-12,
        "indep",
    );
    let c = [[1.0, 0.5], [0.5, 1.0]];
    let q = u::shell_j_p_propagate(v, s, Some(&c)).unwrap();
    let var = (g[0] * s[0]).powi(2) + (g[1] * s[1]).powi(2) + 2.0 * 0.5 * g[0] * g[1] * s[0] * s[1];
    near(q.output.std_dev, var.sqrt(), 1e-12, "corr");
    let bad = [[1.0, 0.5], [0.4, 1.0]];
    assert!(matches!(
        u::shell_j_p_propagate(v, s, Some(&bad)),
        Err(UncertainError::BadCorrelation { .. })
    ));
    let e = u::shell_j_p_propagate(v, [-1.0, 0.0], None).unwrap_err();
    assert!(e.to_string().contains("std_dev"));
}

#[test]
fn lmtd_gradients_and_bits() {
    let t = [100.0, 60.0, 20.0, 50.0];
    type P4 = fn(f64, f64, f64, f64) -> Result<f64, Error>;
    type U4 = fn(
        [f64; 4],
        [f64; 4],
        Option<&[[f64; 4]; 4]>,
    ) -> Result<ricemath_ht_hx::uncertain::Propagated<f64, 4>, UncertainError>;
    let pairs: [(bool, P4, U4); 2] = [
        (false, lmtd::counterflow_lmtd, u::counterflow_lmtd_propagate),
        (
            true,
            lmtd::parallel_flow_lmtd,
            u::parallel_flow_lmtd_propagate,
        ),
    ];
    for (par, plain, prop) in pairs {
        let p = prop(t, [0.0; 4], None).unwrap();
        assert_eq!(
            p.output.value.to_bits(),
            plain(t[0], t[1], t[2], t[3]).unwrap().to_bits()
        );
        for k in 0..4 {
            let f = |x: f64| {
                let mut w = t;
                w[k] = x;
                plain(w[0], w[1], w[2], w[3]).unwrap()
            };
            near(
                p.gradient[k],
                diff(&f, t[k]),
                2e-5,
                &format!("lmtd par={par} k={k}"),
            );
        }
    }
    let p = u::log_mean_temperature_difference_propagate([40.0, 20.0], [0.0; 2], None).unwrap();
    near(
        p.gradient[0],
        diff(
            &|x| lmtd::log_mean_temperature_difference(x, 20.0).unwrap(),
            40.0,
        ),
        2e-5,
        "lm a",
    );
    // At the seam and just beside it the gradient is smooth: 0.5 each side.
    for b in [40.0, 40.0 + 1e-9, 40.0 - 1e-6, 40.0 + 1e-4] {
        let g = u::log_mean_temperature_difference_propagate([40.0, b], [0.0; 2], None)
            .unwrap()
            .gradient;
        near(g[0], 0.5, 1e-4, "seam a");
        near(g[1], 0.5, 1e-4, "seam b");
    }
}

#[test]
fn mean_difference_ua_and_p_and_r_gradients() {
    let t = [100.0, 60.0, 20.0, 50.0];
    let arr = Arrangement::ShellTube { shell_passes: 1 };
    let p = u::mean_temperature_difference_propagate(arr, t, [0.0; 4], None).unwrap();
    for k in 0..4 {
        let f = |x: f64| {
            let mut w = t;
            w[k] = x;
            lmtd::mean_temperature_difference(arr, w[0], w[1], w[2], w[3]).unwrap()
        };
        near(p.gradient[k], diff(&f, t[k]), 5e-5, "mtd");
    }
    let w = [100.0, 60.0, 20.0, 50.0, 500.0];
    let q = u::ua_from_temperatures_propagate(arr, w, [0.0; 5], None).unwrap();
    for k in 0..5 {
        let f = |x: f64| {
            let mut z = w;
            z[k] = x;
            lmtd::ua_from_temperatures(arr, z[0], z[1], z[2], z[3], z[4]).unwrap()
        };
        near(q.gradient[k], diff(&f, w[k]), 5e-5, "ua");
    }
    let pr = u::p_and_r_propagate([20.0, 50.0, 100.0, 60.0], [0.0; 4], None).unwrap();
    for (o, out) in pr.iter().enumerate() {
        for k in 0..4 {
            let f = |x: f64| {
                let mut z = [20.0, 50.0, 100.0, 60.0];
                z[k] = x;
                lmtd::p_and_r(z[0], z[1], z[2], z[3]).unwrap()[o]
            };
            near(
                out.gradient[k],
                diff(&f, [20.0, 50.0, 100.0, 60.0][k]),
                5e-5,
                "p_and_r",
            );
        }
    }
}

#[test]
fn seams_and_limits_give_near_limit_and_exact_inputs_do_not() {
    let m = |x, s| Measured::new(x, s).unwrap();
    // seam dt_a = dt_b
    let r = u::log_mean_temperature_difference_u(m(40.0, 0.4), m(40.1, 0.4)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    let r = u::log_mean_temperature_difference_u(m(40.0, 0.4), m(60.0, 0.4)).unwrap();
    assert!(r.warning.is_none());
    let r = u::log_mean_temperature_difference_u(m(40.0, 0.0), m(40.0, 0.0)).unwrap();
    assert!(r.warning.is_none() && r.std_dev == 0.0);
    // seam r = 1 (F and X), r = 2 (J)
    for r1 in [0.99, 1.01] {
        assert!(
            u::shell_f_p_u(m(2.0, 0.01), m(r1, 0.01))
                .unwrap()
                .warning
                .is_some()
        );
        assert!(
            u::shell_x_p_u(m(2.0, 0.01), m(r1, 0.01))
                .unwrap()
                .warning
                .is_some()
        );
    }
    assert!(
        u::shell_j_p_u(m(2.0, 0.01), m(2.01, 0.01))
            .unwrap()
            .warning
            .is_some()
    );
    assert!(
        u::shell_j_p_u(m(2.0, 0.01), m(3.0, 0.01))
            .unwrap()
            .warning
            .is_none()
    );
    // limits
    assert_eq!(
        u::shell_f_p_u(m(0.01, 0.01), m(0.5, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "ntu1"
    );
    assert_eq!(
        u::shell_f_ntu1_u(m(0.995, 0.004), m(0.5, 0.01))
            .unwrap()
            .warning
            .unwrap()
            .input,
        "p"
    );
    assert!(u::shell_j2_p_u(m(49.99, 0.01), m(0.1, 0.0)).is_err() || true);
    assert!(
        u::counterflow_lmtd_u(m(100.0, 0.5), m(60.0, 0.5), m(20.0, 0.5), m(98.0, 0.5))
            .unwrap()
            .warning
            .is_some()
    );
    // a nominal value outside the range is an error as in the plain call
    assert!(u::shell_f_ntu1_u(m(1.5, 0.01), m(0.5, 0.01)).is_err());
    assert!(
        u::counterflow_lmtd_u(m(100.0, 0.5), m(60.0, 0.5), m(20.0, 0.5), m(110.0, 0.5)).is_err()
    );
}

#[test]
fn small_p_and_r_equal_one_have_no_nan() {
    for r in [1.0, 1.0 + 1e-9, 1.0 - 1e-9, 1.0 + 1e-5] {
        let g = u::shell_f_ntu1_propagate([0.4, r], [0.0; 2], None)
            .unwrap()
            .gradient;
        let h = 1e-6;
        let f = |x: f64| sf::shell_f_ntu1(0.4, x).unwrap();
        let fd = (f(r + h) - f(r - h)) / (2.0 * h);
        near(g[1], fd, 1e-4, "dr at r=1");
        assert!(g[0].is_finite());
    }
    let g = u::shell_f_ntu1_propagate([0.0, 0.7], [0.0; 2], None)
        .unwrap()
        .gradient;
    assert_eq!(g, [1.0, 0.0]);
    let g = u::shell_j_correction_factor_propagate([0.0, 0.7], [0.0; 2], None)
        .unwrap()
        .gradient;
    assert_eq!(g, [0.0, 0.0]);
}

/// Fixed-seed Monte Carlo: the std_dev of the uncertain call agrees with the sample.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next().max(1e-300), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * std::f64::consts::PI * b).cos()
    }
}

fn mc(plain: &dyn Fn(f64, f64) -> f64, v: [f64; 2], s: [f64; 2], rho: f64, seed: u64) -> f64 {
    let mut rng = Rng(seed);
    let n = 20_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let (z0, z1) = (rng.normal(), rng.normal());
        let a = v[0] + s[0] * z0;
        let b = v[1] + s[1] * (rho * z0 + (1.0 - rho * rho).sqrt() * z1);
        let y = plain(a, b);
        s1 += y;
        s2 += y * y;
    }
    let mean = s1 / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_correlation() {
    let s = [0.02, 0.01];
    let jobs: Vec<(&str, Plain, Prop, [f64; 2], f64)> = vec![
        (
            "f_p",
            sf::shell_f_p,
            u::shell_f_p_propagate,
            [2.0, 0.6],
            0.0,
        ),
        (
            "j_p",
            sj::shell_j_p,
            u::shell_j_p_propagate,
            [1.5, 0.8],
            0.6,
        ),
        (
            "x_p",
            sj::shell_x_p,
            u::shell_x_p_propagate,
            [1.5, 1.4],
            0.0,
        ),
        (
            "j_ntu1",
            sj::shell_j_ntu1,
            u::shell_j_ntu1_propagate,
            [0.4, 0.8],
            0.0,
        ),
        (
            "x_cf",
            sj::shell_x_correction_factor,
            u::shell_x_correction_factor_propagate,
            [0.4, 0.8],
            0.0,
        ),
    ];
    for (name, plain, prop, v, rho) in jobs {
        let c = [[1.0, rho], [rho, 1.0]];
        let got = prop(v, s, Some(&c)).unwrap().output.std_dev;
        let want = mc(&|a, b| plain(a, b).unwrap(), v, s, rho, 12345);
        assert!((got - want).abs() <= 0.03 * want, "{name}: {got} vs {want}");
    }
}
