//go:build cgo

package hthxcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm
#include "ricemath_hx.h"
// A bridge owns its output and detail. Float results widen exactly to double.
typedef struct { rm_hx_rating value; rm_hx_error_detail detail; } result;
#define SCALAR(name, suffix, T, params, args) static result call_##name##suffix params { result r = {0}; T out = 0; r.detail.code = rm_hx_##name##suffix args; r.value.duty = out; return r; }
#define BOTH(name, params, args) SCALAR(name, , double, params, args) SCALAR(name, _f32, float, params, args)
#define RATE(suffix, T, params, args) static result call_rate##suffix params { result r = {0}; T out = {0}; r.detail.code = rm_hx_rate##suffix args; r.value.duty = out.duty; r.value.t_hot_out = out.t_hot_out; r.value.t_cold_out = out.t_cold_out; return r; }
#define RATING(name, params, args) RATE(, rm_hx_rating, params, args) RATE(_f32, rm_hx_rating_f32, params, args)
BOTH(counterflow_effectiveness, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(parallel_flow_effectiveness, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(phase_change_effectiveness, (double a0), (a0, &out, &r.detail))
BOTH(counterflow_ntu, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(parallel_flow_ntu, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(phase_change_ntu, (double a0), (a0, &out, &r.detail))
BOTH(log_mean_temperature_difference, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(counterflow_lmtd, (double a0, double a1, double a2, double a3), (a0, a1, a2, a3, &out, &r.detail))
BOTH(parallel_flow_lmtd, (double a0, double a1, double a2, double a3), (a0, a1, a2, a3, &out, &r.detail))
BOTH(crossflow_unmixed_effectiveness, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(crossflow_cmax_mixed_effectiveness, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(crossflow_cmin_mixed_effectiveness, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(crossflow_both_mixed_effectiveness, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(crossflow_cmax_mixed_ntu, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(crossflow_cmin_mixed_ntu, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(crossflow_unmixed_ntu, (double a0, double a1), (a0, a1, &out, &r.detail))
BOTH(shell_tube_effectiveness, (double a0, double a1, uint32_t a2), (a0, a1, a2, &out, &r.detail))
BOTH(shell_tube_ntu, (double a0, double a1, uint32_t a2), (a0, a1, a2, &out, &r.detail))
BOTH(shell_tube_correction_factor, (double a0, double a1, uint32_t a2), (a0, a1, a2, &out, &r.detail))
BOTH(shell_tube_max_p, (double a0, uint32_t a1), (a0, a1, &out, &r.detail))
BOTH(effectiveness, (int32_t a0, uint32_t a1, double a2, double a3), (a0, a1, a2, a3, &out, &r.detail))
RATING(rate, (int32_t a0, uint32_t a1, double a2, double a3, double a4, double a5, double a6), (a0, a1, a2, a3, a4, a5, a6, &out, &r.detail))
*/
import "C"

import (
	"fmt"

	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
)

func statusError(d *C.rm_hx_error_detail) error {
	reason := C.GoString(&d.reason[0])
	switch C.rm_hx_error_kind(d.code) {
	case C.RM_HX_OK:
		return nil
	case C.RM_HX_INVALID_INPUT:
		return &hthx.InvalidInputError{Name: C.GoString(&d.field[0]), Reason: reason}
	case C.RM_HX_NO_VALUE:
		return &hthx.NoValueError{Reason: reason}
	case C.RM_HX_NO_CONVERGENCE:
		return &hthx.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("hthxcgo: status %d (%s): %s", int32(d.code), C.GoString(C.rm_hx_error_kind_name(d.code)), reason)
	}
}
func value[T hthx.Float](r C.result) (T, error) { return T(r.value.duty), statusError(&r.detail) }
func rated[T hthx.Float](r C.result) (hthx.Rating[T], error) {
	return hthx.Rating[T]{Duty: T(r.value.duty), THotOut: T(r.value.t_hot_out), TColdOut: T(r.value.t_cold_out)}, statusError(&r.detail)
}

// Version returns the Rust C library version.
func Version() string { return C.GoString(C.rm_hx_version()) }

// ErrorKind extracts the kind byte from a C status code.
func ErrorKind(code int32) int32 { return int32(C.rm_hx_error_kind(C.int32_t(code))) }

// ErrorKindName returns the stable name of a C status kind.
func ErrorKindName(code int32) string { return C.GoString(C.rm_hx_error_kind_name(C.int32_t(code))) }

// CounterflowEffectiveness calls the Rust counterflow_effectiveness function.
func CounterflowEffectiveness(ntu, cr float64) (float64, error) {
	return value[float64](C.call_counterflow_effectiveness(C.double(ntu), C.double(cr)))
}

// CounterflowEffectivenessF32 calls the Rust counterflow_effectiveness_f32 function.
func CounterflowEffectivenessF32(ntu, cr float32) (float32, error) {
	return value[float32](C.call_counterflow_effectiveness_f32(C.double(ntu), C.double(cr)))
}

// ParallelFlowEffectiveness calls the Rust parallel_flow_effectiveness function.
func ParallelFlowEffectiveness(ntu, cr float64) (float64, error) {
	return value[float64](C.call_parallel_flow_effectiveness(C.double(ntu), C.double(cr)))
}

// ParallelFlowEffectivenessF32 calls the Rust parallel_flow_effectiveness_f32 function.
func ParallelFlowEffectivenessF32(ntu, cr float32) (float32, error) {
	return value[float32](C.call_parallel_flow_effectiveness_f32(C.double(ntu), C.double(cr)))
}

// PhaseChangeEffectiveness calls the Rust phase_change_effectiveness function.
func PhaseChangeEffectiveness(ntu float64) (float64, error) {
	return value[float64](C.call_phase_change_effectiveness(C.double(ntu)))
}

// PhaseChangeEffectivenessF32 calls the Rust phase_change_effectiveness_f32 function.
func PhaseChangeEffectivenessF32(ntu float32) (float32, error) {
	return value[float32](C.call_phase_change_effectiveness_f32(C.double(ntu)))
}

// CounterflowNtu calls the Rust counterflow_ntu function.
func CounterflowNtu(effectiveness, cr float64) (float64, error) {
	return value[float64](C.call_counterflow_ntu(C.double(effectiveness), C.double(cr)))
}

// CounterflowNtuF32 calls the Rust counterflow_ntu_f32 function.
func CounterflowNtuF32(effectiveness, cr float32) (float32, error) {
	return value[float32](C.call_counterflow_ntu_f32(C.double(effectiveness), C.double(cr)))
}

// ParallelFlowNtu calls the Rust parallel_flow_ntu function.
func ParallelFlowNtu(effectiveness, cr float64) (float64, error) {
	return value[float64](C.call_parallel_flow_ntu(C.double(effectiveness), C.double(cr)))
}

// ParallelFlowNtuF32 calls the Rust parallel_flow_ntu_f32 function.
func ParallelFlowNtuF32(effectiveness, cr float32) (float32, error) {
	return value[float32](C.call_parallel_flow_ntu_f32(C.double(effectiveness), C.double(cr)))
}

// PhaseChangeNtu calls the Rust phase_change_ntu function.
func PhaseChangeNtu(effectiveness float64) (float64, error) {
	return value[float64](C.call_phase_change_ntu(C.double(effectiveness)))
}

// PhaseChangeNtuF32 calls the Rust phase_change_ntu_f32 function.
func PhaseChangeNtuF32(effectiveness float32) (float32, error) {
	return value[float32](C.call_phase_change_ntu_f32(C.double(effectiveness)))
}

// LogMeanTemperatureDifference calls the Rust log_mean_temperature_difference function.
func LogMeanTemperatureDifference(dtA, dtB float64) (float64, error) {
	return value[float64](C.call_log_mean_temperature_difference(C.double(dtA), C.double(dtB)))
}

// LogMeanTemperatureDifferenceF32 calls the Rust log_mean_temperature_difference_f32 function.
func LogMeanTemperatureDifferenceF32(dtA, dtB float32) (float32, error) {
	return value[float32](C.call_log_mean_temperature_difference_f32(C.double(dtA), C.double(dtB)))
}

// CounterflowLmtd calls the Rust counterflow_lmtd function.
func CounterflowLmtd(tHotIn, tHotOut, tColdIn, tColdOut float64) (float64, error) {
	return value[float64](C.call_counterflow_lmtd(C.double(tHotIn), C.double(tHotOut), C.double(tColdIn), C.double(tColdOut)))
}

// CounterflowLmtdF32 calls the Rust counterflow_lmtd_f32 function.
func CounterflowLmtdF32(tHotIn, tHotOut, tColdIn, tColdOut float32) (float32, error) {
	return value[float32](C.call_counterflow_lmtd_f32(C.double(tHotIn), C.double(tHotOut), C.double(tColdIn), C.double(tColdOut)))
}

// ParallelFlowLmtd calls the Rust parallel_flow_lmtd function.
func ParallelFlowLmtd(tHotIn, tHotOut, tColdIn, tColdOut float64) (float64, error) {
	return value[float64](C.call_parallel_flow_lmtd(C.double(tHotIn), C.double(tHotOut), C.double(tColdIn), C.double(tColdOut)))
}

// ParallelFlowLmtdF32 calls the Rust parallel_flow_lmtd_f32 function.
func ParallelFlowLmtdF32(tHotIn, tHotOut, tColdIn, tColdOut float32) (float32, error) {
	return value[float32](C.call_parallel_flow_lmtd_f32(C.double(tHotIn), C.double(tHotOut), C.double(tColdIn), C.double(tColdOut)))
}

// CrossflowUnmixedEffectiveness calls the Rust crossflow_unmixed_effectiveness function.
func CrossflowUnmixedEffectiveness(ntu, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_unmixed_effectiveness(C.double(ntu), C.double(cr)))
}

// CrossflowUnmixedEffectivenessF32 calls the Rust crossflow_unmixed_effectiveness_f32 function.
func CrossflowUnmixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_unmixed_effectiveness_f32(C.double(ntu), C.double(cr)))
}

// CrossflowCmaxMixedEffectiveness calls the Rust crossflow_cmax_mixed_effectiveness function.
func CrossflowCmaxMixedEffectiveness(ntu, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_cmax_mixed_effectiveness(C.double(ntu), C.double(cr)))
}

// CrossflowCmaxMixedEffectivenessF32 calls the Rust crossflow_cmax_mixed_effectiveness_f32 function.
func CrossflowCmaxMixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_cmax_mixed_effectiveness_f32(C.double(ntu), C.double(cr)))
}

// CrossflowCminMixedEffectiveness calls the Rust crossflow_cmin_mixed_effectiveness function.
func CrossflowCminMixedEffectiveness(ntu, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_cmin_mixed_effectiveness(C.double(ntu), C.double(cr)))
}

// CrossflowCminMixedEffectivenessF32 calls the Rust crossflow_cmin_mixed_effectiveness_f32 function.
func CrossflowCminMixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_cmin_mixed_effectiveness_f32(C.double(ntu), C.double(cr)))
}

// CrossflowBothMixedEffectiveness calls the Rust crossflow_both_mixed_effectiveness function.
func CrossflowBothMixedEffectiveness(ntu, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_both_mixed_effectiveness(C.double(ntu), C.double(cr)))
}

// CrossflowBothMixedEffectivenessF32 calls the Rust crossflow_both_mixed_effectiveness_f32 function.
func CrossflowBothMixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_both_mixed_effectiveness_f32(C.double(ntu), C.double(cr)))
}

// CrossflowCmaxMixedNtu calls the Rust crossflow_cmax_mixed_ntu function.
func CrossflowCmaxMixedNtu(effectiveness, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_cmax_mixed_ntu(C.double(effectiveness), C.double(cr)))
}

// CrossflowCmaxMixedNtuF32 calls the Rust crossflow_cmax_mixed_ntu_f32 function.
func CrossflowCmaxMixedNtuF32(effectiveness, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_cmax_mixed_ntu_f32(C.double(effectiveness), C.double(cr)))
}

// CrossflowCminMixedNtu calls the Rust crossflow_cmin_mixed_ntu function.
func CrossflowCminMixedNtu(effectiveness, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_cmin_mixed_ntu(C.double(effectiveness), C.double(cr)))
}

// CrossflowCminMixedNtuF32 calls the Rust crossflow_cmin_mixed_ntu_f32 function.
func CrossflowCminMixedNtuF32(effectiveness, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_cmin_mixed_ntu_f32(C.double(effectiveness), C.double(cr)))
}

// CrossflowUnmixedNtu calls the Rust crossflow_unmixed_ntu function.
func CrossflowUnmixedNtu(effectiveness, cr float64) (float64, error) {
	return value[float64](C.call_crossflow_unmixed_ntu(C.double(effectiveness), C.double(cr)))
}

// CrossflowUnmixedNtuF32 calls the Rust crossflow_unmixed_ntu_f32 function.
func CrossflowUnmixedNtuF32(effectiveness, cr float32) (float32, error) {
	return value[float32](C.call_crossflow_unmixed_ntu_f32(C.double(effectiveness), C.double(cr)))
}

// ShellTubeEffectiveness calls the Rust shell_tube_effectiveness function.
func ShellTubeEffectiveness(ntu, cr float64, shellPasses uint32) (float64, error) {
	return value[float64](C.call_shell_tube_effectiveness(C.double(ntu), C.double(cr), C.uint32_t(shellPasses)))
}

// ShellTubeEffectivenessF32 calls the Rust shell_tube_effectiveness_f32 function.
func ShellTubeEffectivenessF32(ntu, cr float32, shellPasses uint32) (float32, error) {
	return value[float32](C.call_shell_tube_effectiveness_f32(C.double(ntu), C.double(cr), C.uint32_t(shellPasses)))
}

// ShellTubeNtu calls the Rust shell_tube_ntu function.
func ShellTubeNtu(effectiveness, cr float64, shellPasses uint32) (float64, error) {
	return value[float64](C.call_shell_tube_ntu(C.double(effectiveness), C.double(cr), C.uint32_t(shellPasses)))
}

// ShellTubeNtuF32 calls the Rust shell_tube_ntu_f32 function.
func ShellTubeNtuF32(effectiveness, cr float32, shellPasses uint32) (float32, error) {
	return value[float32](C.call_shell_tube_ntu_f32(C.double(effectiveness), C.double(cr), C.uint32_t(shellPasses)))
}

// ShellTubeCorrectionFactor calls the Rust shell_tube_correction_factor function.
func ShellTubeCorrectionFactor(p, r float64, shellPasses uint32) (float64, error) {
	return value[float64](C.call_shell_tube_correction_factor(C.double(p), C.double(r), C.uint32_t(shellPasses)))
}

// ShellTubeCorrectionFactorF32 calls the Rust shell_tube_correction_factor_f32 function.
func ShellTubeCorrectionFactorF32(p, r float32, shellPasses uint32) (float32, error) {
	return value[float32](C.call_shell_tube_correction_factor_f32(C.double(p), C.double(r), C.uint32_t(shellPasses)))
}

// ShellTubeMaxP calls the Rust shell_tube_max_p function.
func ShellTubeMaxP(r float64, shellPasses uint32) (float64, error) {
	return value[float64](C.call_shell_tube_max_p(C.double(r), C.uint32_t(shellPasses)))
}

// ShellTubeMaxPF32 calls the Rust shell_tube_max_p_f32 function.
func ShellTubeMaxPF32(r float32, shellPasses uint32) (float32, error) {
	return value[float32](C.call_shell_tube_max_p_f32(C.double(r), C.uint32_t(shellPasses)))
}

// Effectiveness calls the Rust effectiveness function.
func Effectiveness(arrangement hthx.Arrangement, ntu, cr float64) (float64, error) {
	return value[float64](C.call_effectiveness(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.double(ntu), C.double(cr)))
}

// EffectivenessF32 calls the Rust effectiveness_f32 function.
func EffectivenessF32(arrangement hthx.Arrangement, ntu, cr float32) (float32, error) {
	return value[float32](C.call_effectiveness_f32(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.double(ntu), C.double(cr)))
}

// Rate calls the Rust rate function.
func Rate(arrangement hthx.Arrangement, tHotIn, tColdIn, cHot, cCold, ua float64) (hthx.Rating[float64], error) {
	return rated[float64](C.call_rate(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.double(tHotIn), C.double(tColdIn), C.double(cHot), C.double(cCold), C.double(ua)))
}

// RateF32 calls the Rust rate_f32 function.
func RateF32(arrangement hthx.Arrangement, tHotIn, tColdIn, cHot, cCold, ua float32) (hthx.Rating[float32], error) {
	return rated[float32](C.call_rate_f32(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.double(tHotIn), C.double(tColdIn), C.double(cHot), C.double(cCold), C.double(ua)))
}
