#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    macro_rules! precision_tests {
        ($name:ident, $t:ty, $cf:ident, $pf:ident, $pc:ident, $ci:ident, $pi:ident, $pci:ident, $lm:ident, $cl:ident, $pl:ident) => {
            mod $name {
                use super::*;
                macro_rules! check {
                    ($export:ident, $core:path, $($arg:expr),+) => {{
                        let mut out: $t = -123.0;
                        let expected = $core($($arg),+);
                        // SAFETY: out is aligned and valid for one write.
                        let code = unsafe { $export($($arg),+, &raw mut out) };
                        match expected {
                            Ok(value) => {
                                assert_eq!(code, RM_HX_OK);
                                assert_eq!(out.to_bits(), value.to_bits());
                            }
                            Err(error) => {
                                assert_eq!(code, error_code(&error, &[]));
                                assert_eq!(out.to_bits(), (-123.0 as $t).to_bits());
                            }
                        }
                    }};
                }
                #[test]
                fn core_bits() {
                    for (ntu, cr) in [(0.0, 0.0), (1.0, 1.0), (2.0, 0.5), (10.0, 0.9)] {
                        check!($cf, ricemath_ht_hx::flow::counterflow_effectiveness, ntu, cr);
                        check!($pf, ricemath_ht_hx::flow::parallel_flow_effectiveness, ntu, cr);
                        check!($pc, ricemath_ht_hx::flow::phase_change_effectiveness, ntu);
                    }
                    for (effectiveness, cr) in [(0.0, 0.0), (0.5, 0.5), (0.9, 1.0)] {
                        check!($ci, ricemath_ht_hx::flow_inverse::counterflow_ntu, effectiveness, cr);
                        check!($pi, ricemath_ht_hx::flow_inverse::parallel_flow_ntu, effectiveness, cr);
                        check!($pci, ricemath_ht_hx::flow_inverse::phase_change_ntu, effectiveness);
                    }
                    for (a, b) in [(7.0, 7.0), (60.0, 20.0)] {
                        check!($lm, ricemath_ht_hx::lmtd::log_mean_temperature_difference, a, b);
                    }
                    for (hi, ho, ci, co) in [(100.0, 80.0, 20.0, 40.0), (100.0, 100.0, 20.0, 20.0)] {
                        check!($cl, ricemath_ht_hx::lmtd::counterflow_lmtd, hi, ho, ci, co);
                        check!($pl, ricemath_ht_hx::lmtd::parallel_flow_lmtd, hi, ho, ci, co);
                    }
                }
                #[test]
                fn errors_and_exact_values() {
                    macro_rules! status {
                        ($want:expr, $value:expr, $export:ident, $($arg:expr),+) => {{
                            let mut out: $t = -123.0;
                            // SAFETY: out is aligned and valid for one write.
                            assert_eq!(unsafe { $export($($arg),+, &raw mut out) }, $want);
                            let value: $t = $value;
                            assert_eq!(out.to_bits(), value.to_bits());
                            assert_eq!(rm_hx_error_kind($want), $want & 255);
                        }};
                    }
                    status!(0, 0.5, $cf, 1.0, 1.0);
                    status!(0, 60.0, $cl, 100.0, 80.0, 20.0, 40.0);
                    status!(257, -123.0, $cf, -1.0, 0.5);
                    status!(513, -123.0, $cf, 1.0, 2.0);
                    status!(2, -123.0, $cl, 100.0, 80.0, 90.0, 40.0);
                    status!(2, -123.0, $ci, 1.0, 1.0);
                    status!(257, -123.0, $lm, <$t>::NAN, 1.0);
                    // SAFETY: null is explicitly permitted by the C boundary.
                    assert_eq!(unsafe { $cf(-1.0, 2.0, core::ptr::null_mut()) }, 772);
                    // SAFETY: null is explicitly permitted by the C boundary.
                    assert_eq!(unsafe { $pci(0.5, core::ptr::null_mut()) }, 516);
                }
            }
        };
    }
    precision_tests!(double, f64, rm_hx_counterflow_effectiveness, rm_hx_parallel_flow_effectiveness, rm_hx_phase_change_effectiveness, rm_hx_counterflow_ntu, rm_hx_parallel_flow_ntu, rm_hx_phase_change_ntu, rm_hx_log_mean_temperature_difference, rm_hx_counterflow_lmtd, rm_hx_parallel_flow_lmtd);
    precision_tests!(single, f32, rm_hx_counterflow_effectiveness_f32, rm_hx_parallel_flow_effectiveness_f32, rm_hx_phase_change_effectiveness_f32, rm_hx_counterflow_ntu_f32, rm_hx_parallel_flow_ntu_f32, rm_hx_phase_change_ntu_f32, rm_hx_log_mean_temperature_difference_f32, rm_hx_counterflow_lmtd_f32, rm_hx_parallel_flow_lmtd_f32);

    #[test]
    fn codes_and_arrangements() {
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 3);
        assert_eq!(error_code(&Error::InvalidInput { name: "x", reason: "r" }, &["a"]), 1);
        assert!(matches!(arrangement(7, 1), Err(Error::InvalidInput { name: "arrangement", .. })));
        let expected = [Arrangement::Counterflow, Arrangement::ParallelFlow, Arrangement::ShellTube { shell_passes: 3 }, Arrangement::CrossflowUnmixed, Arrangement::CrossflowCmaxMixed, Arrangement::CrossflowCminMixed, Arrangement::CrossflowBothMixed];
        for (code, value) in (0..=6).zip(expected) {
            assert_eq!(arrangement(code, 3), Ok(value));
        }
    }

    #[test]
    fn strings_and_version() {
        assert_eq!(rm_hx_error_kind(513), 1);
        for (code, name) in [(0, c"ok"), (1, c"invalid_input"), (2, c"no_value"), (3, c"no_convergence"), (4, c"null_pointer"), (5, c"panic"), (6, c"unknown_error"), (99, c"unknown")] {
            // SAFETY: every name export returns a static nul-terminated string.
            assert_eq!(unsafe { CStr::from_ptr(rm_hx_error_kind_name(code)) }, name);
        }
        // SAFETY: version returns a static nul-terminated string.
        assert_eq!(unsafe { CStr::from_ptr(rm_hx_version()) }.to_bytes(), ricemath_ht_hx::VERSION.as_bytes());
    }

    #[test]
    fn rating_layout_and_conversion() {
        macro_rules! layout {
            ($t:ty, $size:expr, $hot:expr, $cold:expr) => {
                assert_eq!(size_of::<RmHxRating<$t>>(), $size);
                assert_eq!(core::mem::offset_of!(RmHxRating<$t>, duty), 0);
                assert_eq!(core::mem::offset_of!(RmHxRating<$t>, t_hot_out), $hot);
                assert_eq!(core::mem::offset_of!(RmHxRating<$t>, t_cold_out), $cold);
                let r = RmHxRating::from(Rating { duty: 1.0, t_hot_out: 2.0, t_cold_out: 3.0 });
                assert_eq!(r, RmHxRating::<$t> { duty: 1.0, t_hot_out: 2.0, t_cold_out: 3.0 });
            };
        }
        layout!(f64, 24, 8, 16);
        layout!(f32, 12, 4, 8);
    }
}
