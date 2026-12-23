//! Replays `tests/data/uncertain_reference.tsv` (mpmath, 50 digits) against the gradient of each
//! `_propagate` function of part 1, at relative tolerance 1e-9 for f64.
use ricemath_ht_hx::uncertain_calls as u;

const TSV: &str = include_str!("data/uncertain_reference.tsv");
const TOL: f64 = 1e-9;

fn close(got: f64, want: f64, what: &str) {
    let scale = want.abs().max(1e-300);
    assert!(
        (got - want).abs() <= TOL * scale,
        "{what}: got {got}, want {want}"
    );
}

#[test]
fn gradients_agree_with_mpmath() {
    let mut rows = 0;
    for line in TSV.lines().filter(|l| !l.is_empty()) {
        if line.starts_with("p3:") {
            continue; // part 3 rows: replayed by tests/uncertain_part3.rs
        }
        let f: Vec<&str> = line.split('\t').collect();
        let x0: f64 = f[1].parse().unwrap();
        if f[0] == "phase_change_ntu" {
            let g = u::phase_change_ntu_propagate([x0], [0.0], None)
                .unwrap()
                .gradient;
            close(g[0], f[3].parse().unwrap(), line);
            rows += 1;
            continue;
        }
        let x1: f64 = f[2].parse().unwrap();
        let (w0, w1): (f64, f64) = (f[3].parse().unwrap(), f[4].parse().unwrap());
        let (v, s) = ([x0, x1], [0.0, 0.0]);
        let g = match f[0] {
            "crossflow_cmax_mixed_effectiveness" => {
                u::crossflow_cmax_mixed_effectiveness_propagate(v, s, None)
            }
            "crossflow_cmin_mixed_effectiveness" => {
                u::crossflow_cmin_mixed_effectiveness_propagate(v, s, None)
            }
            "crossflow_both_mixed_effectiveness" => {
                u::crossflow_both_mixed_effectiveness_propagate(v, s, None)
            }
            "crossflow_unmixed_effectiveness" => {
                u::crossflow_unmixed_effectiveness_propagate(v, s, None)
            }
            "counterflow_ntu" => u::counterflow_ntu_propagate(v, s, None),
            "parallel_flow_ntu" => u::parallel_flow_ntu_propagate(v, s, None),
            "crossflow_cmax_mixed_ntu" => u::crossflow_cmax_mixed_ntu_propagate(v, s, None),
            "crossflow_cmin_mixed_ntu" => u::crossflow_cmin_mixed_ntu_propagate(v, s, None),
            "crossflow_both_mixed_ntu" => u::crossflow_both_mixed_ntu_propagate(v, s, None),
            "crossflow_unmixed_ntu" => u::crossflow_unmixed_ntu_propagate(v, s, None),
            other => panic!("unknown function {other}"),
        }
        .unwrap()
        .gradient;
        close(g[0], w0, line);
        close(g[1], w1, line);
        rows += 1;
    }
    assert!(rows >= 40);
}
