#![expect(
    clippy::cast_possible_truncation,
    clippy::float_cmp,
    reason = "lint standard v1 baseline: refactory clears it"
)]
//! The replay helper accepts the oracle and rejects wrong results: each `should_panic` test
//! gives the helper a broken result and expects the panic with the list of failed rows. The
//! accept tests feed the helper the fixture values themselves (no function of the crate), so
//! they prove that the bounds and the properties of the fixtures hold for exact data, for
//! every function of the plan.

mod common;

use std::collections::HashMap;

use common::{Table, opt};
use ricemath_ht_hx::flow::{
    counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness,
};
use ricemath_ht_hx::{Error, Float};

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_value_off_by_a_small_factor() {
    common::replay::<f64, _>("counterflow_effectiveness", |_, a| {
        counterflow_effectiveness(a[0], a[1]).map(|v| v * (1.0 + 1e-12))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_an_f32_value_off_by_a_small_factor() {
    common::replay::<f32, _>("parallel_flow_effectiveness", |_, a| {
        parallel_flow_effectiveness(a[0], a[1]).map(|v| v * (1.0 + 1e-5))
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_missing_input_check() {
    common::replay::<f64, _>("phase_change_effectiveness", |_, a| {
        phase_change_effectiveness(a[0].abs())
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_wrong_error_name() {
    common::replay::<f64, _>("counterflow_effectiveness", |_, a| {
        counterflow_effectiveness(a[0], a[1]).map_err(|_| Error::InvalidInput {
            name: "x",
            reason: "test",
        })
    });
}

#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_a_falling_value() {
    common::replay::<f64, _>("parallel_flow_effectiveness", |_, a| {
        parallel_flow_effectiveness(a[0], a[1]).map(|v| if a[0] > 20.0 { v * 0.999 } else { v })
    });
}

/// The textbook counterflow form `(1 - exp(-x)) / (1 - Cr exp(-x))` cancels at a small NTU and
/// at Cr near 1: the fixture rows reject it.
#[test]
#[should_panic(expected = "failed rows")]
fn replay_rejects_the_textbook_counterflow_form() {
    common::replay::<f64, _>("counterflow_effectiveness", |_, a| {
        let (n, c) = (a[0], a[1]);
        counterflow_effectiveness(n, c)?;
        if c == 1.0 {
            return Ok(n / (1.0 + n));
        }
        let e = (-n * (1.0 - c)).exp();
        Ok((1.0 - e) / (1.0 - c * e))
    });
}

/// The fixture result of each row, by (function, variant, bits of the arguments).
struct Oracle {
    map: HashMap<(String, String, Vec<u64>), Result<f64, String>>,
}

impl Oracle {
    fn new<T: Float>() -> Self {
        let t = Table::read::<T>();
        let (f, v, e, o) = (
            t.col("function"),
            t.col("variant"),
            t.col("error"),
            t.col("o"),
        );
        let mut map = HashMap::new();
        for r in &t.rows {
            let key: Vec<u64> = common::args::<T>(&t, r)
                .iter()
                .map(|x| x.to_f64().to_bits())
                .collect();
            let want = match opt(&r[o]) {
                Some(x) => Ok(x),
                None => Err(r[e].clone()),
            };
            map.insert((r[f].clone(), r[v].clone(), key), want);
        }
        Self { map }
    }

    fn get<T: Float>(&self, function: &str, variant: &str, args: &[T]) -> Result<T, Error> {
        let key = (
            function.to_string(),
            variant.to_string(),
            args.iter().map(|x| x.to_f64().to_bits()).collect(),
        );
        match self.map.get(&key) {
            Some(Ok(x)) => Ok(T::from_f64(*x)),
            Some(Err(e)) => match e.strip_prefix("InvalidInput:") {
                Some(name) => Err(Error::InvalidInput {
                    name: Box::leak(name.to_string().into_boxed_str()),
                    reason: "fixture",
                }),
                None => Err(Error::NoValue { reason: "fixture" }),
            },
            None => panic!("no fixture row {key:?}"),
        }
    }
}

fn helpers_accept_the_oracle<T: Float>() -> (usize, usize) {
    let oracle = Oracle::new::<T>();
    let t = Table::read::<T>();
    let fcol = t.col("function");
    let mut names: Vec<String> = t.rows.iter().map(|r| r[fcol].clone()).collect();
    names.sort();
    names.dedup();
    let mut rows = 0;
    for function in &names {
        let r = common::replay::<T, _>(function, |v, a| oracle.get(function, v, a));
        rows += r.rows;
        // The f64 file holds the oracle as f64 values; the rounding to f32 is half a unit.
        assert!(r.worst <= 0.5, "{function}: {}", r.worst);
    }
    (names.len(), rows)
}

#[test]
fn helpers_accept_the_f64_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f64>();
    assert_eq!(functions, 22);
    assert_eq!(rows, Table::read::<f64>().rows.len());
}

#[test]
fn helpers_accept_the_f32_oracle() {
    let (functions, rows) = helpers_accept_the_oracle::<f32>();
    assert_eq!(functions, 22);
    assert_eq!(rows, Table::read::<f32>().rows.len());
}

/// A row of the f32 file holds f32 values: the arguments round-trip through f32.
#[test]
fn f32_arguments_are_f32_values() {
    let t = Table::read::<f32>();
    for c in ["a1", "a2", "a3", "a4", "a5"] {
        let i = t.col(c);
        for r in &t.rows {
            if let Some(v) = opt(&r[i]) {
                assert!(v.is_nan() || f64::from(v as f32) == v, "{c} {v}");
            }
        }
    }
}

/// The variant texts of the fixture name valid arrangements, fields and pass counts.
#[test]
fn variants_parse() {
    let t = Table::read::<f64>();
    let (f, v) = (t.col("function"), t.col("variant"));
    for r in &t.rows {
        match r[f].as_str() {
            "effectiveness" => {
                common::arrangement(&r[v]);
            }
            "rate" => {
                common::arrangement(&r[v]);
                let rating = ricemath_ht_hx::Rating {
                    duty: 1.0_f64,
                    t_hot_out: 2.0,
                    t_cold_out: 3.0,
                };
                assert!(common::field(&r[v], rating) >= 1.0);
            }
            name if name.starts_with("shell_tube_") => {
                common::passes(&r[v]);
            }
            _ => assert_eq!(r[v], "-"),
        }
    }
}
