//! Part 3 uncertain forms (shell and tube, flow, rating): the replay of the `p3:` rows of
//! `tests/data/uncertain_reference.tsv` (mpmath, 50 digits), the bits of the value, exact inputs,
//! `near_limit`, the seam `c_hot = c_cold`, and a fixed-seed Monte Carlo run.
use ricemath_ht_hx::uncertain::{Measured, Propagated, UncertainError, WarningKind};
use ricemath_ht_hx::uncertain_part3 as u;
use ricemath_ht_hx::{Arrangement, flow, rating, shell_tube as st};

const TSV: &str = include_str!("data/uncertain_reference.tsv");
const TOL: f64 = 1e-9;

fn arr(v: &str) -> Arrangement {
    match v {
        "counterflow" => Arrangement::Counterflow,
        "shell2" => Arrangement::ShellTube { shell_passes: 2 },
        "crossflow_unmixed" => Arrangement::CrossflowUnmixed,
        other => panic!("arrangement {other}"),
    }
}

fn grad2(key: &str, n: u32, v: [f64; 2]) -> [f64; 2] {
    let s = [0.0; 2];
    let g = |p: Result<Propagated<f64, 2>, UncertainError>| {
        p.unwrap_or_else(|e| panic!("{key} {v:?}: {e}")).gradient
    };
    match key {
        "counterflow_effectiveness" => g(u::counterflow_effectiveness_propagate(v, s, None)),
        "parallel_flow_effectiveness" => g(u::parallel_flow_effectiveness_propagate(v, s, None)),
        "shell_tube_effectiveness" => g(u::shell_tube_effectiveness_propagate(v, s, None, n)),
        "shell_tube_ntu" => g(u::shell_tube_ntu_propagate(v, s, None, n)),
        "series_counterflow_effectiveness" => {
            g(u::series_counterflow_effectiveness_propagate(v, s, None, n))
        }
        "series_counterflow_unit_effectiveness" => g(
            u::series_counterflow_unit_effectiveness_propagate(v, s, None, n),
        ),
        "series_parallel_effectiveness" => {
            g(u::series_parallel_effectiveness_propagate(v, s, None, n))
        }
        "series_parallel_unit_effectiveness" => g(u::series_parallel_unit_effectiveness_propagate(
            v, s, None, n,
        )),
        other => panic!("function {other}"),
    }
}

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= TOL * want.abs().max(1e-12),
        "{what}: got {got}, want {want}"
    );
}

#[test]
fn gradients_agree_with_mpmath() {
    let mut rows = 0;
    for line in TSV.lines().filter(|l| l.starts_with("p3:")) {
        let f: Vec<&str> = line.split('\t').collect();
        let key: Vec<&str> = f[0].split(':').collect();
        let x: Vec<f64> = f[1].split(',').map(|t| t.parse().unwrap()).collect();
        let w: Vec<f64> = f[2].split(',').map(|t| t.parse().unwrap()).collect();
        let got: Vec<f64> = match (key[1], x.len()) {
            ("phase_change_effectiveness", 1) => {
                u::phase_change_effectiveness_propagate([x[0]], [0.0], None)
                    .unwrap()
                    .gradient
                    .to_vec()
            }
            ("rate", 5) => {
                let v = [x[0], x[1], x[2], x[3], x[4]];
                let o = u::rate_propagate(arr(key[2]), v, [0.0; 5], None).unwrap();
                let k = ["duty", "t_hot_out", "t_cold_out"]
                    .iter()
                    .position(|l| *l == key[3])
                    .unwrap();
                o[k].unwrap().gradient.to_vec()
            }
            ("size_ua", 5) => {
                let v = [x[0], x[1], x[2], x[3], x[4]];
                u::size_ua_propagate(arr(key[2]), v, [0.0; 5], None)
                    .unwrap()
                    .gradient
                    .to_vec()
            }
            (name, 6) => {
                let v = [x[0], x[1], x[2], x[3], x[4], x[5]];
                let o = if name == "counterflow_temperatures_at" {
                    u::counterflow_temperatures_at_propagate(v, [0.0; 6], None)
                } else {
                    u::parallel_flow_temperatures_at_propagate(v, [0.0; 6], None)
                }
                .unwrap();
                o[usize::from(key[3] == "cold")].unwrap().gradient.to_vec()
            }
            (name, 2) => {
                let n: u32 = key[2].parse().unwrap_or(1);
                grad2(name, n, [x[0], x[1]]).to_vec()
            }
            other => panic!("row {other:?}"),
        };
        assert_eq!(got.len(), w.len(), "{line}");
        for (i, (g, e)) in got.iter().zip(&w).enumerate() {
            close(*g, *e, &format!("{} input {i} at {:?}", f[0], x));
        }
        rows += 1;
    }
    assert!(rows >= 80, "{rows} rows");
}

fn m(x: f64, s: f64) -> Measured<f64> {
    Measured::new(x, s).unwrap()
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_exact_inputs_give_zero() {
    let a = Arrangement::ShellTube { shell_passes: 2 };
    let r = u::effectiveness_u(a, m(1.5, 0.0), m(0.4, 0.0)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        rating::effectiveness(a, 1.5_f64, 0.4).unwrap().to_bits()
    );
    assert_eq!(r.std_dev, 0.0);
    let r = u::shell_tube_ntu_u(m(0.5, 0.01), m(0.5, 0.01), 2).unwrap();
    assert_eq!(
        r.value.to_bits(),
        st::shell_tube_ntu(0.5_f64, 0.5, 2).unwrap().to_bits()
    );
    let t = u::counterflow_temperatures_at_u(
        m(100.0, 0.0),
        m(20.0, 0.0),
        m(2.0, 0.0),
        m(3.0, 0.0),
        m(4.0, 0.0),
        m(0.4, 0.0),
    )
    .unwrap();
    let want = flow::counterflow_temperatures_at(100.0_f64, 20.0, 2.0, 3.0, 4.0, 0.4).unwrap();
    assert_eq!(t[0].unwrap().value.to_bits(), want[0].to_bits());
    assert_eq!(t[1].unwrap().value.to_bits(), want[1].to_bits());
    assert_eq!(t[0].unwrap().std_dev, 0.0);
    let p = u::phase_change_effectiveness_u(m(1.0, 0.0)).unwrap();
    assert_eq!(p.std_dev, 0.0);
}

#[test]
fn bad_std_dev_and_bad_correlation_are_errors() {
    let e = u::counterflow_effectiveness_propagate([1.0, 0.5], [-1.0, 0.0], None);
    assert!(matches!(e, Err(UncertainError::BadStdDev { .. })));
    let c = [[1.0, 0.5], [0.4, 1.0]];
    let e = u::counterflow_effectiveness_propagate([1.0, 0.5], [0.1, 0.1], Some(&c));
    assert!(matches!(e, Err(UncertainError::BadCorrelation { .. })));
    let e = u::ntu_propagate(Arrangement::CrossflowBothMixed, [0.3, 0.5], [0.0; 2], None);
    assert!(e.is_err());
}

#[test]
fn near_limit_names_the_input() {
    let r = u::counterflow_effectiveness_u(m(0.01, 0.01), m(0.5, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().kind, WarningKind::NearLimit);
    assert_eq!(r.warning.unwrap().input, "ntu");
    let r = u::counterflow_effectiveness_u(m(2.0, 0.01), m(0.99, 0.01)).unwrap();
    assert_eq!(r.warning.unwrap().input, "cr");
    let r = u::counterflow_effectiveness_u(m(2.0, 0.01), m(0.5, 0.01)).unwrap();
    assert!(r.warning.is_none());
    let r = u::rate_u(
        Arrangement::Counterflow,
        m(100.0, 0.5),
        m(99.5, 0.5),
        m(2.0, 0.01),
        m(3.0, 0.01),
        m(4.0, 0.01),
    )
    .unwrap();
    assert_eq!(r.duty.unwrap().warning.unwrap().input, "t_hot_in");
}

/// A fixed-seed generator (xorshift) for the Monte Carlo runs.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        f64::from(u32::try_from(self.0 >> 32).unwrap_or(0)) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (self.next().max(1e-300), self.next());
        (-2.0 * a.ln()).sqrt() * (2.0 * core::f64::consts::PI * b).cos()
    }
}

fn mc(
    plain: &dyn Fn(&[f64]) -> f64,
    v: &[f64],
    s: &[f64],
    rho: Option<(usize, usize, f64)>,
) -> f64 {
    let mut rng = Rng(987_654_321);
    let n = 200_000;
    let (mut s1, mut s2) = (0.0, 0.0);
    for _ in 0..n {
        let z: Vec<f64> = v.iter().map(|_| rng.normal()).collect();
        let mut x: Vec<f64> = v
            .iter()
            .zip(s)
            .zip(&z)
            .map(|((a, b), c)| a + b * c)
            .collect();
        if let Some((i, j, r)) = rho {
            x[j] = v[j] + s[j] * (r * z[i] + (1.0 - r * r).sqrt() * z[j]);
        }
        let y = plain(&x);
        s1 += y;
        s2 += y * y;
    }
    let mean = s1 / f64::from(n);
    (s2 / f64::from(n) - mean * mean).sqrt()
}

type Case = (
    &'static str,
    Box<dyn Fn(&[f64]) -> f64>,
    Vec<f64>,
    Vec<f64>,
    Option<f64>,
);

fn mc_cases(a: Arrangement) -> Vec<Case> {
    let s2 = vec![0.02, 0.01];
    let cases: Vec<Case> = vec![
        (
            "shell_tube_effectiveness",
            Box::new(|x| st::shell_tube_effectiveness(x[0], x[1], 2).unwrap()),
            vec![1.5, 0.6],
            s2.clone(),
            None,
        ),
        (
            "series_parallel_effectiveness",
            Box::new(|x| st::series_parallel_effectiveness(x[0], x[1], 3).unwrap()),
            vec![0.3, 0.5],
            s2.clone(),
            Some(0.6),
        ),
        (
            "effectiveness",
            Box::new(move |x| rating::effectiveness(a, x[0], x[1]).unwrap()),
            vec![2.0, 0.4],
            s2,
            None,
        ),
        (
            "rate",
            Box::new(|x| {
                rating::rate(Arrangement::Counterflow, x[0], x[1], x[2], x[3], x[4])
                    .unwrap()
                    .duty
            }),
            vec![100.0, 20.0, 2.0, 3.0, 4.0],
            vec![0.5, 0.5, 0.02, 0.02, 0.03],
            None,
        ),
        (
            "parallel_flow_temperatures_at",
            Box::new(|x| {
                flow::parallel_flow_temperatures_at(x[0], x[1], x[2], x[3], x[4], x[5]).unwrap()[1]
            }),
            vec![100.0, 20.0, 2.0, 3.0, 4.0, 0.5],
            vec![0.5, 0.5, 0.02, 0.02, 0.03, 0.01],
            None,
        ),
    ];
    cases
}

fn got_std(name: &str, a: Arrangement, v: &[f64], s: &[f64]) -> f64 {
    match name {
        "shell_tube_effectiveness" => {
            u::shell_tube_effectiveness_u(m(v[0], s[0]), m(v[1], s[1]), 2)
                .unwrap()
                .std_dev
        }
        "series_parallel_effectiveness" => {
            let c = [[1.0, 0.6], [0.6, 1.0]];
            u::series_parallel_effectiveness_propagate([v[0], v[1]], [s[0], s[1]], Some(&c), 3)
                .unwrap()
                .output
                .std_dev
        }
        "effectiveness" => {
            u::effectiveness_u(a, m(v[0], s[0]), m(v[1], s[1]))
                .unwrap()
                .std_dev
        }
        "rate" => {
            let r = u::rate_u(
                Arrangement::Counterflow,
                m(v[0], s[0]),
                m(v[1], s[1]),
                m(v[2], s[2]),
                m(v[3], s[3]),
                m(v[4], s[4]),
            )
            .unwrap();
            r.duty.unwrap().std_dev
        }
        _ => {
            let r = u::parallel_flow_temperatures_at_u(
                m(v[0], s[0]),
                m(v[1], s[1]),
                m(v[2], s[2]),
                m(v[3], s[3]),
                m(v[4], s[4]),
                m(v[5], s[5]),
            )
            .unwrap();
            r[1].unwrap().std_dev
        }
    }
}

#[test]
fn monte_carlo_agrees_for_five_functions_one_with_correlation() {
    let a = Arrangement::ShellTube { shell_passes: 2 };
    let cases = mc_cases(a);
    for (name, plain, v, s, rho) in cases {
        let want = mc(&*plain, &v, &s, rho.map(|r| (0, 1, r)));
        let got = got_std(name, a, &v, &s);
        assert!((got - want).abs() <= 0.06 * want, "{name}: {got} vs {want}");
    }
}

#[test]
fn equal_capacity_rates_is_a_corner_and_the_std_dev_is_not_below_monte_carlo() {
    // c_hot = c_cold: the smaller capacity rate changes side, so `cr` has a kink there.
    let v = [100.0, 20.0, 2.5, 2.5, 4.0];
    let s = [0.5, 0.5, 0.05, 0.05, 0.03];
    let r = u::rate_u(
        Arrangement::Counterflow,
        m(v[0], s[0]),
        m(v[1], s[1]),
        m(v[2], s[2]),
        m(v[3], s[3]),
        m(v[4], s[4]),
    )
    .unwrap();
    for (f, k) in [(r.duty, 0), (r.t_hot_out, 1), (r.t_cold_out, 2)] {
        let f = f.unwrap();
        assert_eq!(f.warning.unwrap().kind, WarningKind::NearLimit);
        let want = mc(
            &|x| {
                let q =
                    rating::rate(Arrangement::Counterflow, x[0], x[1], x[2], x[3], x[4]).unwrap();
                [q.duty, q.t_hot_out, q.t_cold_out][k]
            },
            &v,
            &s,
            None,
        );
        assert!(
            f.std_dev >= 0.99 * want,
            "output {k}: {} vs {want}",
            f.std_dev
        );
    }
    let sz = u::size_ua_u(
        Arrangement::Counterflow,
        m(100.0, 0.5),
        m(20.0, 0.5),
        m(2.5, 0.05),
        m(2.5, 0.05),
        m(100.0, 1.0),
    )
    .unwrap();
    assert_eq!(sz.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn dispatcher_gradient_equals_the_direct_function() {
    let a = Arrangement::ShellTube { shell_passes: 4 };
    let d = u::effectiveness_propagate(a, [1.1, 0.7], [0.0; 2], None).unwrap();
    let e = u::shell_tube_effectiveness_propagate([1.1, 0.7], [0.0; 2], None, 4).unwrap();
    assert_eq!(d.gradient, e.gradient);
    let d = u::ntu_propagate(Arrangement::ParallelFlow, [0.3, 0.5], [0.0; 2], None).unwrap();
    assert!(d.gradient[0] > 0.0);
}

#[test]
fn series_and_shell_edges_have_finite_slopes_or_say_unavailable() {
    // cr = 1: the limit of the general formula.
    let p = u::series_counterflow_effectiveness_propagate([0.4, 1.0], [0.0; 2], None, 3).unwrap();
    let h = 1e-6;
    let f = |c: f64| st::series_counterflow_effectiveness(0.4, c, 3).unwrap();
    let fd = (3.0 * f(1.0) - 4.0 * f(1.0 - h) + f(1.0 - 2.0 * h)) / (2.0 * h);
    assert!(
        (p.gradient[1] - fd).abs() < 1e-5,
        "{} vs {fd}",
        p.gradient[1]
    );
    let p = u::shell_tube_effectiveness_propagate([1.3, 1.0], [0.0; 2], None, 2).unwrap();
    let f = |c: f64| st::shell_tube_effectiveness(1.3, c, 2).unwrap();
    let fd = (3.0 * f(1.0) - 4.0 * f(1.0 - h) + f(1.0 - 2.0 * h)) / (2.0 * h);
    assert!(
        (p.gradient[1] - fd).abs() < 1e-5,
        "{} vs {fd}",
        p.gradient[1]
    );
    // The unit effectiveness at the end of the range (effectiveness 1) has no finite slope for cr < 1.
    let e = u::series_counterflow_unit_effectiveness_propagate([1.0, 0.5], [0.0; 2], None, 2);
    assert!(matches!(e, Err(UncertainError::Unavailable(_))));
    // Zero NTU.
    let p = u::shell_tube_ntu_propagate([0.0, 0.5], [0.1, 0.1], None, 2).unwrap();
    assert_eq!(p.gradient, [1.0, 0.0]);
}
