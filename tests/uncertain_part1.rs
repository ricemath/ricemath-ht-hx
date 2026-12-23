//! Uncertain forms of part 1: bits of the value, exact gradient (checked against a central
//! difference of the plain function), exact inputs, `near_limit`, bad inputs.
use ricemath_ht_hx::uncertain::{Measured, UncertainError, WarningKind};
use ricemath_ht_hx::uncertain_calls as u;
use ricemath_ht_hx::{Error, correction as co, flow_inverse as fi};
use ricemath_ht_hx::{crossflow_inverse as cinv, crossflow_mixed as cm, crossflow_unmixed as cu};

type Plain = fn(f64, f64) -> Result<f64, Error>;
type Prop = fn(
    [f64; 2],
    [f64; 2],
    Option<&[[f64; 2]; 2]>,
) -> Result<ricemath_ht_hx::uncertain::Propagated<f64, 2>, UncertainError>;

fn cases() -> Vec<(&'static str, Plain, Prop, [f64; 2])> {
    vec![
        (
            "cmax_eff",
            cm::crossflow_cmax_mixed_effectiveness,
            u::crossflow_cmax_mixed_effectiveness_propagate,
            [2.0, 0.6],
        ),
        (
            "cmin_eff",
            cm::crossflow_cmin_mixed_effectiveness,
            u::crossflow_cmin_mixed_effectiveness_propagate,
            [2.0, 0.6],
        ),
        (
            "both_eff",
            cm::crossflow_both_mixed_effectiveness,
            u::crossflow_both_mixed_effectiveness_propagate,
            [1.2, 0.7],
        ),
        (
            "cmax_ntu",
            cm::crossflow_cmax_mixed_ntu,
            u::crossflow_cmax_mixed_ntu_propagate,
            [0.5, 0.6],
        ),
        (
            "cmin_ntu",
            cm::crossflow_cmin_mixed_ntu,
            u::crossflow_cmin_mixed_ntu_propagate,
            [0.5, 0.6],
        ),
        (
            "both_ntu",
            cm::crossflow_both_mixed_ntu,
            u::crossflow_both_mixed_ntu_propagate,
            [0.5, 0.6],
        ),
        (
            "unmixed_eff",
            cu::crossflow_unmixed_effectiveness,
            u::crossflow_unmixed_effectiveness_propagate,
            [2.0, 0.6],
        ),
        (
            "unmixed_approx",
            cu::crossflow_unmixed_effectiveness_approx,
            u::crossflow_unmixed_effectiveness_approx_propagate,
            [2.0, 0.6],
        ),
        (
            "unmixed_ntu",
            cinv::crossflow_unmixed_ntu,
            u::crossflow_unmixed_ntu_propagate,
            [0.5, 0.6],
        ),
        (
            "counter_ntu",
            fi::counterflow_ntu,
            u::counterflow_ntu_propagate,
            [0.5, 0.6],
        ),
        (
            "parallel_ntu",
            fi::parallel_flow_ntu,
            u::parallel_flow_ntu_propagate,
            [0.4, 0.6],
        ),
    ]
}

#[test]
fn value_has_the_bits_of_the_plain_result_and_gradient_is_exact() {
    for (name, plain, prop, x) in cases() {
        let p = prop(x, [0.01, 0.02], None).unwrap();
        assert_eq!(
            p.output.value.to_bits(),
            plain(x[0], x[1]).unwrap().to_bits(),
            "{name}"
        );
        for i in 0..2 {
            let h = 1e-6;
            let (mut a, mut b) = (x, x);
            a[i] += h;
            b[i] -= h;
            let fd = (plain(a[0], a[1]).unwrap() - plain(b[0], b[1]).unwrap()) / (2.0 * h);
            let tol = 1e-6 * fd.abs().max(1.0);
            assert!(
                (p.gradient[i] - fd).abs() < tol,
                "{name} d{i}: {} vs {fd}",
                p.gradient[i]
            );
        }
        let want = (p.gradient[0].powi(2) * 1e-4 + p.gradient[1].powi(2) * 4e-4).sqrt();
        assert!(
            (p.output.std_dev - want).abs() <= 1e-12 * want.max(1e-300),
            "{name}"
        );
    }
}

#[test]
fn exact_inputs_give_std_dev_zero_and_a_full_gradient() {
    for (name, plain, prop, x) in cases() {
        let p = prop(x, [0.0, 0.0], None).unwrap();
        assert_eq!(p.output.std_dev, 0.0, "{name}");
        assert_eq!(
            p.output.value.to_bits(),
            plain(x[0], x[1]).unwrap().to_bits()
        );
        assert!(
            p.gradient.iter().all(|g| g.is_finite() && *g != 0.0),
            "{name}"
        );
    }
}

#[test]
fn correlation_changes_the_std_dev_and_a_bad_matrix_is_refused() {
    let x = [2.0_f64, 0.6];
    let s = [0.05, 0.05];
    let id = u::crossflow_unmixed_effectiveness_propagate(x, s, None).unwrap();
    let r = [[1.0, 0.9], [0.9, 1.0]];
    let c = u::crossflow_unmixed_effectiveness_propagate(x, s, Some(&r)).unwrap();
    assert_ne!(id.output.std_dev, c.output.std_dev);
    let g = c.gradient;
    let want =
        (g[0] * g[0] * 0.0025 + g[1] * g[1] * 0.0025 + 2.0 * g[0] * g[1] * 0.0025 * 0.9).sqrt();
    assert!((c.output.std_dev - want).abs() < 1e-12);
    for bad in [
        [[1.0, 0.5], [0.4, 1.0]],
        [[2.0, 0.0], [0.0, 1.0]],
        [[1.0, 1.5], [1.5, 1.0]],
    ] {
        let e = u::crossflow_unmixed_effectiveness_propagate(x, s, Some(&bad)).unwrap_err();
        assert!(matches!(e, UncertainError::BadCorrelation { .. }), "{e}");
    }
}

#[test]
fn bad_std_dev_names_std_dev() {
    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let e = Measured::new(1.0, bad).unwrap_err();
        assert_eq!(e.to_string(), "std_dev is negative, infinite or NaN");
        let e =
            u::crossflow_unmixed_effectiveness_propagate([2.0, 0.6], [bad, 0.0], None).unwrap_err();
        assert_eq!(
            e.to_string(),
            "std_dev of input `ntu` is negative, infinite or NaN"
        );
    }
}

#[test]
fn near_limit_warns_and_a_nominal_outside_the_range_is_an_error() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = u::counterflow_ntu_u(m(0.5, 0.01), m(0.95, 0.03)).unwrap();
    let w = r.warning.unwrap();
    assert_eq!((w.kind, w.input), (WarningKind::NearLimit, "cr"));
    assert_eq!(w.to_string(), "near_limit: cr");
    assert!(r.to_string().contains("(warning: near_limit: cr)"));
    let ok = u::counterflow_ntu_u(m(0.5, 0.01), m(0.5, 0.01)).unwrap();
    assert!(ok.warning.is_none());
    let e = u::counterflow_ntu_u(m(0.5, 0.01), m(1.5, 0.01)).unwrap_err();
    assert!(matches!(
        e,
        UncertainError::Plain(Error::InvalidInput { name: "cr", .. })
    ));
}

#[test]
fn phase_change_and_shell_tube_forms() {
    let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
    let r = u::phase_change_ntu_u(m(0.5, 0.01)).unwrap();
    assert_eq!(
        r.value.to_bits(),
        fi::phase_change_ntu(0.5_f64).unwrap().to_bits()
    );
    assert!((r.std_dev - 0.01 / 0.5).abs() < 1e-12);
    for passes in [1_u32, 2] {
        let f = u::shell_tube_correction_factor_u(m(0.3, 0.005), m(1.5, 0.01), passes).unwrap();
        assert_eq!(
            f.value.to_bits(),
            co::shell_tube_correction_factor(0.3_f64, 1.5, passes)
                .unwrap()
                .to_bits()
        );
        assert!(f.std_dev > 0.0);
    }
    let q = u::shell_tube_max_p_u(m(1.5, 0.01), 2).unwrap();
    assert_eq!(
        q.value.to_bits(),
        co::shell_tube_max_p(1.5_f64, 2).unwrap().to_bits()
    );
}

#[test]
fn both_mixed_correction_factor_matches_a_central_difference() {
    use ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor as f;
    let f = f::<f64>;
    for x in [[0.4_f64, 0.6], [0.3, 1.5]] {
        let p = u::crossflow_both_mixed_correction_factor_propagate(x, [0.0, 0.0], None).unwrap();
        assert_eq!(p.output.value.to_bits(), f(x[0], x[1]).unwrap().to_bits());
        for i in 0..2 {
            let h = 1e-6;
            let (mut a, mut b) = (x, x);
            a[i] += h;
            b[i] -= h;
            let fd = (f(a[0], a[1]).unwrap() - f(b[0], b[1]).unwrap()) / (2.0 * h);
            assert!(
                (p.gradient[i] - fd).abs() < 1e-5 * fd.abs().max(1.0),
                "{x:?} {i}: {} {fd}",
                p.gradient[i]
            );
        }
    }
}
