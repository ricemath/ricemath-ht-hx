//! Reference replay and identities for equal units in series.
use ricemath_ht_hx::shell_tube::{
    series_counterflow_effectiveness, series_counterflow_unit_effectiveness,
    series_parallel_effectiveness, series_parallel_unit_effectiveness,
};

#[test]
fn series_identity() {
    assert_eq!(series_counterflow_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
    assert_eq!(series_counterflow_unit_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
    assert_eq!(series_parallel_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
    assert_eq!(series_parallel_unit_effectiveness(0.5_f64, 0.5, 1), Ok(0.5));
}
