//go:build cgo

package hthxcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm
#include "ricemath_hx.h"
// Each dispatch owns its output and error record. Widening float to double is exact.
typedef struct { rm_hx_rating value; rm_hx_error_detail detail; } result;
#define SCALAR(name, suffix, T, args) { T out = 0; r.detail.code = rm_hx_##name##suffix args; r.value.duty = out; }
#define CASE(id, name, args) case id: if (single) SCALAR(name, _f32, float, args) else SCALAR(name, , double, args) break;
#define RATE(suffix, T) { T out = {0}; r.detail.code = rm_hx_rate##suffix((int32_t)a[0], shells, a[1], a[2], a[3], a[4], a[5], &out, &r.detail); r.value.duty = out.duty; r.value.t_hot_out = out.t_hot_out; r.value.t_cold_out = out.t_cold_out; }
#define RATING() if (single) RATE(_f32, rm_hx_rating_f32) else RATE(, rm_hx_rating)
static result invoke(int op, int single, uint32_t shells, const double *a) {
 result r = {0};
 switch (op) {
CASE(0, counterflow_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(1, parallel_flow_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(2, phase_change_effectiveness, (a[0], &out, &r.detail))
CASE(3, counterflow_ntu, (a[0], a[1], &out, &r.detail))
CASE(4, parallel_flow_ntu, (a[0], a[1], &out, &r.detail))
CASE(5, phase_change_ntu, (a[0], &out, &r.detail))
CASE(6, log_mean_temperature_difference, (a[0], a[1], &out, &r.detail))
CASE(7, counterflow_lmtd, (a[0], a[1], a[2], a[3], &out, &r.detail))
CASE(8, parallel_flow_lmtd, (a[0], a[1], a[2], a[3], &out, &r.detail))
CASE(9, crossflow_unmixed_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(10, crossflow_cmax_mixed_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(11, crossflow_cmin_mixed_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(12, crossflow_both_mixed_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(13, crossflow_cmax_mixed_ntu, (a[0], a[1], &out, &r.detail))
CASE(14, crossflow_cmin_mixed_ntu, (a[0], a[1], &out, &r.detail))
CASE(15, crossflow_unmixed_ntu, (a[0], a[1], &out, &r.detail))
CASE(16, shell_tube_effectiveness, (a[0], a[1], shells, &out, &r.detail))
CASE(17, shell_tube_ntu, (a[0], a[1], shells, &out, &r.detail))
CASE(18, shell_tube_correction_factor, (a[0], a[1], shells, &out, &r.detail))
CASE(19, shell_tube_max_p, (a[0], shells, &out, &r.detail))
CASE(20, effectiveness, ((int32_t)a[0], shells, a[1], a[2], &out, &r.detail))
case 21: RATING(); break;
 default: r.detail.code = RM_HX_UNKNOWN_ERROR;
 }
 return r;
}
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

func invoke[T hthx.Float](op int, shells uint32, values ...T) C.result {
	var args [6]C.double
	for i, v := range values {
		args[i] = C.double(v)
	}
	var single C.int
	if _, ok := any(values[0]).(float32); ok {
		single = 1
	}
	return C.invoke(C.int(op), single, C.uint32_t(shells), &args[0])
}

func scalar[T hthx.Float](op int, shells uint32, values ...T) (T, error) {
	r := invoke(op, shells, values...)
	return T(r.value.duty), statusError(&r.detail)
}

func rated[T hthx.Float](op int, shells uint32, values ...T) (hthx.Rating[T], error) {
	r := invoke(op, shells, values...)
	return hthx.Rating[T]{Duty: T(r.value.duty), THotOut: T(r.value.t_hot_out), TColdOut: T(r.value.t_cold_out)}, statusError(&r.detail)
}

// Version returns the Rust C library version.
func Version() string { return C.GoString(C.rm_hx_version()) }

// ErrorKind extracts the kind byte from a C status code.
func ErrorKind(code int32) int32 { return int32(C.rm_hx_error_kind(C.int32_t(code))) }

// ErrorKindName returns the stable name of a C status kind.
func ErrorKindName(code int32) string { return C.GoString(C.rm_hx_error_kind_name(C.int32_t(code))) }

// CounterflowEffectiveness calls Rust counterflow_effectiveness.
func CounterflowEffectiveness(ntu, cr float64) (float64, error) { return scalar(0, 0, ntu, cr) }

// CounterflowEffectivenessF32 calls Rust counterflow_effectiveness_f32.
func CounterflowEffectivenessF32(ntu, cr float32) (float32, error) { return scalar(0, 0, ntu, cr) }

// ParallelFlowEffectiveness calls Rust parallel_flow_effectiveness.
func ParallelFlowEffectiveness(ntu, cr float64) (float64, error) { return scalar(1, 0, ntu, cr) }

// ParallelFlowEffectivenessF32 calls Rust parallel_flow_effectiveness_f32.
func ParallelFlowEffectivenessF32(ntu, cr float32) (float32, error) { return scalar(1, 0, ntu, cr) }

// PhaseChangeEffectiveness calls Rust phase_change_effectiveness.
func PhaseChangeEffectiveness(ntu float64) (float64, error) { return scalar(2, 0, ntu) }

// PhaseChangeEffectivenessF32 calls Rust phase_change_effectiveness_f32.
func PhaseChangeEffectivenessF32(ntu float32) (float32, error) { return scalar(2, 0, ntu) }

// CounterflowNtu calls Rust counterflow_ntu.
func CounterflowNtu(effectiveness, cr float64) (float64, error) {
	return scalar(3, 0, effectiveness, cr)
}

// CounterflowNtuF32 calls Rust counterflow_ntu_f32.
func CounterflowNtuF32(effectiveness, cr float32) (float32, error) {
	return scalar(3, 0, effectiveness, cr)
}

// ParallelFlowNtu calls Rust parallel_flow_ntu.
func ParallelFlowNtu(effectiveness, cr float64) (float64, error) {
	return scalar(4, 0, effectiveness, cr)
}

// ParallelFlowNtuF32 calls Rust parallel_flow_ntu_f32.
func ParallelFlowNtuF32(effectiveness, cr float32) (float32, error) {
	return scalar(4, 0, effectiveness, cr)
}

// PhaseChangeNtu calls Rust phase_change_ntu.
func PhaseChangeNtu(effectiveness float64) (float64, error) { return scalar(5, 0, effectiveness) }

// PhaseChangeNtuF32 calls Rust phase_change_ntu_f32.
func PhaseChangeNtuF32(effectiveness float32) (float32, error) { return scalar(5, 0, effectiveness) }

// LogMeanTemperatureDifference calls Rust log_mean_temperature_difference.
func LogMeanTemperatureDifference(dtA, dtB float64) (float64, error) { return scalar(6, 0, dtA, dtB) }

// LogMeanTemperatureDifferenceF32 calls Rust log_mean_temperature_difference_f32.
func LogMeanTemperatureDifferenceF32(dtA, dtB float32) (float32, error) {
	return scalar(6, 0, dtA, dtB)
}

// CounterflowLmtd calls Rust counterflow_lmtd.
func CounterflowLmtd(tHotIn, tHotOut, tColdIn, tColdOut float64) (float64, error) {
	return scalar(7, 0, tHotIn, tHotOut, tColdIn, tColdOut)
}

// CounterflowLmtdF32 calls Rust counterflow_lmtd_f32.
func CounterflowLmtdF32(tHotIn, tHotOut, tColdIn, tColdOut float32) (float32, error) {
	return scalar(7, 0, tHotIn, tHotOut, tColdIn, tColdOut)
}

// ParallelFlowLmtd calls Rust parallel_flow_lmtd.
func ParallelFlowLmtd(tHotIn, tHotOut, tColdIn, tColdOut float64) (float64, error) {
	return scalar(8, 0, tHotIn, tHotOut, tColdIn, tColdOut)
}

// ParallelFlowLmtdF32 calls Rust parallel_flow_lmtd_f32.
func ParallelFlowLmtdF32(tHotIn, tHotOut, tColdIn, tColdOut float32) (float32, error) {
	return scalar(8, 0, tHotIn, tHotOut, tColdIn, tColdOut)
}

// CrossflowUnmixedEffectiveness calls Rust crossflow_unmixed_effectiveness.
func CrossflowUnmixedEffectiveness(ntu, cr float64) (float64, error) { return scalar(9, 0, ntu, cr) }

// CrossflowUnmixedEffectivenessF32 calls Rust crossflow_unmixed_effectiveness_f32.
func CrossflowUnmixedEffectivenessF32(ntu, cr float32) (float32, error) { return scalar(9, 0, ntu, cr) }

// CrossflowCmaxMixedEffectiveness calls Rust crossflow_cmax_mixed_effectiveness.
func CrossflowCmaxMixedEffectiveness(ntu, cr float64) (float64, error) { return scalar(10, 0, ntu, cr) }

// CrossflowCmaxMixedEffectivenessF32 calls Rust crossflow_cmax_mixed_effectiveness_f32.
func CrossflowCmaxMixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return scalar(10, 0, ntu, cr)
}

// CrossflowCminMixedEffectiveness calls Rust crossflow_cmin_mixed_effectiveness.
func CrossflowCminMixedEffectiveness(ntu, cr float64) (float64, error) { return scalar(11, 0, ntu, cr) }

// CrossflowCminMixedEffectivenessF32 calls Rust crossflow_cmin_mixed_effectiveness_f32.
func CrossflowCminMixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return scalar(11, 0, ntu, cr)
}

// CrossflowBothMixedEffectiveness calls Rust crossflow_both_mixed_effectiveness.
func CrossflowBothMixedEffectiveness(ntu, cr float64) (float64, error) { return scalar(12, 0, ntu, cr) }

// CrossflowBothMixedEffectivenessF32 calls Rust crossflow_both_mixed_effectiveness_f32.
func CrossflowBothMixedEffectivenessF32(ntu, cr float32) (float32, error) {
	return scalar(12, 0, ntu, cr)
}

// CrossflowCmaxMixedNtu calls Rust crossflow_cmax_mixed_ntu.
func CrossflowCmaxMixedNtu(effectiveness, cr float64) (float64, error) {
	return scalar(13, 0, effectiveness, cr)
}

// CrossflowCmaxMixedNtuF32 calls Rust crossflow_cmax_mixed_ntu_f32.
func CrossflowCmaxMixedNtuF32(effectiveness, cr float32) (float32, error) {
	return scalar(13, 0, effectiveness, cr)
}

// CrossflowCminMixedNtu calls Rust crossflow_cmin_mixed_ntu.
func CrossflowCminMixedNtu(effectiveness, cr float64) (float64, error) {
	return scalar(14, 0, effectiveness, cr)
}

// CrossflowCminMixedNtuF32 calls Rust crossflow_cmin_mixed_ntu_f32.
func CrossflowCminMixedNtuF32(effectiveness, cr float32) (float32, error) {
	return scalar(14, 0, effectiveness, cr)
}

// CrossflowUnmixedNtu calls Rust crossflow_unmixed_ntu.
func CrossflowUnmixedNtu(effectiveness, cr float64) (float64, error) {
	return scalar(15, 0, effectiveness, cr)
}

// CrossflowUnmixedNtuF32 calls Rust crossflow_unmixed_ntu_f32.
func CrossflowUnmixedNtuF32(effectiveness, cr float32) (float32, error) {
	return scalar(15, 0, effectiveness, cr)
}

// ShellTubeEffectiveness calls Rust shell_tube_effectiveness.
func ShellTubeEffectiveness(ntu, cr float64, shellPasses uint32) (float64, error) {
	return scalar(16, shellPasses, ntu, cr)
}

// ShellTubeEffectivenessF32 calls Rust shell_tube_effectiveness_f32.
func ShellTubeEffectivenessF32(ntu, cr float32, shellPasses uint32) (float32, error) {
	return scalar(16, shellPasses, ntu, cr)
}

// ShellTubeNtu calls Rust shell_tube_ntu.
func ShellTubeNtu(effectiveness, cr float64, shellPasses uint32) (float64, error) {
	return scalar(17, shellPasses, effectiveness, cr)
}

// ShellTubeNtuF32 calls Rust shell_tube_ntu_f32.
func ShellTubeNtuF32(effectiveness, cr float32, shellPasses uint32) (float32, error) {
	return scalar(17, shellPasses, effectiveness, cr)
}

// ShellTubeCorrectionFactor calls Rust shell_tube_correction_factor.
func ShellTubeCorrectionFactor(p, r float64, shellPasses uint32) (float64, error) {
	return scalar(18, shellPasses, p, r)
}

// ShellTubeCorrectionFactorF32 calls Rust shell_tube_correction_factor_f32.
func ShellTubeCorrectionFactorF32(p, r float32, shellPasses uint32) (float32, error) {
	return scalar(18, shellPasses, p, r)
}

// ShellTubeMaxP calls Rust shell_tube_max_p.
func ShellTubeMaxP(r float64, shellPasses uint32) (float64, error) { return scalar(19, shellPasses, r) }

// ShellTubeMaxPF32 calls Rust shell_tube_max_p_f32.
func ShellTubeMaxPF32(r float32, shellPasses uint32) (float32, error) {
	return scalar(19, shellPasses, r)
}

// Effectiveness calls Rust effectiveness.
func Effectiveness(arrangement hthx.Arrangement, ntu, cr float64) (float64, error) {
	return scalar(20, arrangement.ShellPasses, float64(arrangement.Kind), ntu, cr)
}

// EffectivenessF32 calls Rust effectiveness_f32.
func EffectivenessF32(arrangement hthx.Arrangement, ntu, cr float32) (float32, error) {
	return scalar(20, arrangement.ShellPasses, float32(arrangement.Kind), ntu, cr)
}

// Rate calls Rust rate.
func Rate(arrangement hthx.Arrangement, tHotIn, tColdIn, cHot, cCold, ua float64) (hthx.Rating[float64], error) {
	return rated(21, arrangement.ShellPasses, float64(arrangement.Kind), tHotIn, tColdIn, cHot, cCold, ua)
}

// RateF32 calls Rust rate_f32.
func RateF32(arrangement hthx.Arrangement, tHotIn, tColdIn, cHot, cCold, ua float32) (hthx.Rating[float32], error) {
	return rated(21, arrangement.ShellPasses, float32(arrangement.Kind), tHotIn, tColdIn, cHot, cCold, ua)
}
