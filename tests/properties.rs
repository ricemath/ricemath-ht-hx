//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_ht_hx::Arrangement;
use ricemath_ht_hx::batch::p_and_r_batch;
use ricemath_ht_hx::correction::shell_tube_correction_factor;
use ricemath_ht_hx::crossflow_inverse::crossflow_unmixed_ntu;
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_cmax_mixed_effectiveness, crossflow_cmax_mixed_ntu,
};
use ricemath_ht_hx::crossflow_mixed::{
    crossflow_cmin_mixed_effectiveness, crossflow_cmin_mixed_ntu,
};
use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness;
use ricemath_ht_hx::flow::phase_change_effectiveness;
use ricemath_ht_hx::flow::{counterflow_effectiveness, parallel_flow_effectiveness};
use ricemath_ht_hx::flow_inverse::{counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
use ricemath_ht_hx::lmtd::{counterflow_lmtd, log_mean_temperature_difference, parallel_flow_lmtd};
use ricemath_ht_hx::rating::{effectiveness, ntu, rate};
use ricemath_ht_hx::shell_f_h::{shell_f_ntu1, shell_f_p};
use ricemath_ht_hx::shell_tube::{shell_tube_effectiveness, shell_tube_ntu};

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn counterflow_and_parallel_round_trips() {
    law(11, [(0.1, 3.0), (0.0, 0.95)], |[n, cr]| {
        let e = counterflow_effectiveness(n, cr).unwrap();
        close("counterflow ntu", counterflow_ntu(e, cr).unwrap(), n, 1e-8);
        let e = parallel_flow_effectiveness(n, cr).unwrap();
        close("parallel ntu", parallel_flow_ntu(e, cr).unwrap(), n, 1e-8);
    });
}

#[test]
fn phase_change_round_trip_and_order() {
    law(12, [(0.05, 5.0), (0.0, 0.9)], |[n, cr]| {
        let e = phase_change_effectiveness(n).unwrap();
        close("phase change ntu", phase_change_ntu(e).unwrap(), n, 1e-8);
        let c = counterflow_effectiveness(n, cr).unwrap();
        let p = parallel_flow_effectiveness(n, cr).unwrap();
        assert!(
            p <= c * (1.0 + 1e-12),
            "parallel above counterflow at {n} {cr}"
        );
        assert!(
            c <= e * (1.0 + 1e-12),
            "counterflow above phase change at {n} {cr}"
        );
    });
}

#[test]
fn mean_temperature_difference_laws() {
    law(
        13,
        [(1.0, 100.0), (1.0, 100.0), (0.5, 20.0)],
        |[a, b, k]| {
            let m = log_mean_temperature_difference(a, b).unwrap();
            close(
                "symmetry",
                log_mean_temperature_difference(b, a).unwrap(),
                m,
                1e-12,
            );
            close(
                "scale",
                log_mean_temperature_difference(k * a, k * b).unwrap(),
                k * m,
                1e-12,
            );
            assert!(m >= a.min(b) * (1.0 - 1e-12) && m <= a.max(b) * (1.0 + 1e-12));
        },
    );
}

#[test]
fn flow_lmtd_is_not_below_parallel() {
    law(
        14,
        [(380.0, 500.0), (300.0, 360.0), (0.1, 0.5), (0.1, 0.4)],
        |[th, tc, fh, fc]| {
            let h_out = th - fh * (th - tc);
            let c_out = tc + fc * (th - tc) * 0.5;
            let cf = counterflow_lmtd(th, h_out, tc, c_out).unwrap();
            let pf = parallel_flow_lmtd(th, h_out, tc, c_out).unwrap();
            assert!(
                cf >= pf * (1.0 - 1e-12),
                "counterflow lmtd below parallel: {cf} {pf}"
            );
        },
    );
}

#[test]
fn crossflow_round_trips() {
    law(15, [(0.1, 3.0), (0.05, 0.95)], |[n, cr]| {
        let e = crossflow_cmax_mixed_effectiveness(n, cr).unwrap();
        close(
            "cmax ntu",
            crossflow_cmax_mixed_ntu(e, cr).unwrap(),
            n,
            1e-8,
        );
        let e = crossflow_cmin_mixed_effectiveness(n, cr).unwrap();
        close(
            "cmin ntu",
            crossflow_cmin_mixed_ntu(e, cr).unwrap(),
            n,
            1e-8,
        );
        let e = crossflow_unmixed_effectiveness(n, cr).unwrap();
        close(
            "unmixed ntu",
            crossflow_unmixed_ntu(e, cr).unwrap(),
            n,
            1e-6,
        );
    });
}

#[test]
fn shell_tube_round_trip_and_order() {
    law(16, [(0.1, 3.0), (0.05, 0.95)], |[n, cr]| {
        let e = shell_tube_effectiveness(n, cr, 2).unwrap();
        close("shell ntu", shell_tube_ntu(e, cr, 2).unwrap(), n, 1e-6);
        let c = counterflow_effectiveness(n, cr).unwrap();
        assert!(e <= c * (1.0 + 1e-12), "shell and tube above counterflow");
    });
}

#[test]
fn correction_factor_is_at_most_one() {
    law(17, [(0.05, 0.4), (0.1, 1.5)], |[p, r]| {
        if let Ok(f) = shell_tube_correction_factor(p, r, 1) {
            assert!(f > 0.0 && f <= 1.0 + 1e-12, "F = {f} at {p} {r}");
        }
    });
}

#[test]
fn shell_f_p_and_ntu1_are_inverse_functions() {
    law(18, [(0.1, 2.0), (0.2, 1.5)], |[n1, r]| {
        let p = shell_f_p(n1, r).unwrap();
        close("shell f ntu1", shell_f_ntu1(p, r).unwrap(), n1, 1e-6);
    });
}

#[test]
fn rating_laws() {
    law(
        19,
        [
            (350.0, 500.0),
            (280.0, 340.0),
            (5.0, 50.0),
            (5.0, 50.0),
            (0.5, 30.0),
        ],
        |[th, tc, ch, cc, ua]| {
            let r = rate(Arrangement::Counterflow, th, tc, ch, cc, ua).unwrap();
            close("hot side balance", ch * (th - r.t_hot_out), r.duty, 1e-9);
            close("cold side balance", cc * (r.t_cold_out - tc), r.duty, 1e-9);
            let cmin = ch.min(cc);
            let nt = ua / cmin;
            let e = effectiveness(Arrangement::Counterflow, nt, cmin / ch.max(cc)).unwrap();
            close("duty", r.duty, e * cmin * (th - tc), 1e-9);
            close(
                "round trip",
                ntu(Arrangement::Counterflow, e, cmin / ch.max(cc)).unwrap(),
                nt,
                1e-6,
            );
        },
    );
}

#[test]
fn batch_equals_the_plain_call() {
    let mut random = Random(20);
    let mut cols = [[0.0_f64; 8]; 4];
    for i in 0..8 {
        cols[0][i] = random.number(380.0, 500.0);
        cols[1][i] = cols[0][i] - random.number(5.0, 40.0);
        cols[2][i] = random.number(280.0, 320.0);
        cols[3][i] = cols[2][i] + random.number(5.0, 40.0);
    }
    let mut out = [Ok([0.0; 2]); 8];
    p_and_r_batch(&cols[0], &cols[1], &cols[2], &cols[3], &mut out).unwrap();
    for i in 0..8 {
        let one = ricemath_ht_hx::lmtd::p_and_r(cols[0][i], cols[1][i], cols[2][i], cols[3][i]);
        assert_eq!(out[i], one, "row {i}");
    }
}
