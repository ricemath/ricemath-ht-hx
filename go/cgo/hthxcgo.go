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
#define PAIR(name, suffix, T, args) { T out[2] = {0, 0}; r.detail.code = rm_hx_##name##suffix args; r.value.duty = out[0]; r.value.t_hot_out = out[1]; }
#define CASE2(id, name, args) case id: if (single) PAIR(name, _f32, float, args) else PAIR(name, , double, args) break;
#define PEAK(suffix, T) { T out = {0}; r.detail.code = rm_hx_crossflow_both_mixed_peak##suffix(a[0], &out, &r.detail); r.value.duty = out.ntu; r.value.t_hot_out = out.effectiveness; }
// Test hook: a detail record that holds only a status code, with no call.
static void status_only(int32_t code, rm_hx_error_detail *d) { rm_hx_error_detail z = {0}; *d = z; d->code = code; }
#define RATING() if (single) RATE(_f32, rm_hx_rating_f32) else RATE(, rm_hx_rating)
static result invoke(int op, int single, uint32_t shells, const double *a) { result r = {0}; switch (op) {
CASE(0, counterflow_effectiveness, (a[0], a[1], &out, &r.detail)) CASE(1, parallel_flow_effectiveness, (a[0], a[1], &out, &r.detail)) CASE(2, phase_change_effectiveness, (a[0], &out, &r.detail))
CASE(3, counterflow_ntu, (a[0], a[1], &out, &r.detail)) CASE(4, parallel_flow_ntu, (a[0], a[1], &out, &r.detail)) CASE(5, phase_change_ntu, (a[0], &out, &r.detail))
CASE(6, log_mean_temperature_difference, (a[0], a[1], &out, &r.detail)) CASE(7, counterflow_lmtd, (a[0], a[1], a[2], a[3], &out, &r.detail)) CASE(8, parallel_flow_lmtd, (a[0], a[1], a[2], a[3], &out, &r.detail))
CASE(9, crossflow_unmixed_effectiveness, (a[0], a[1], &out, &r.detail)) CASE(10, crossflow_cmax_mixed_effectiveness, (a[0], a[1], &out, &r.detail)) CASE(11, crossflow_cmin_mixed_effectiveness, (a[0], a[1], &out, &r.detail))
CASE(12, crossflow_both_mixed_effectiveness, (a[0], a[1], &out, &r.detail)) CASE(13, crossflow_cmax_mixed_ntu, (a[0], a[1], &out, &r.detail)) CASE(14, crossflow_cmin_mixed_ntu, (a[0], a[1], &out, &r.detail))
CASE(15, crossflow_unmixed_ntu, (a[0], a[1], &out, &r.detail)) CASE(16, shell_tube_effectiveness, (a[0], a[1], shells, &out, &r.detail)) CASE(17, shell_tube_ntu, (a[0], a[1], shells, &out, &r.detail))
CASE(18, shell_tube_correction_factor, (a[0], a[1], shells, &out, &r.detail)) CASE(19, shell_tube_max_p, (a[0], shells, &out, &r.detail)) CASE(20, effectiveness, ((int32_t)a[0], shells, a[1], a[2], &out, &r.detail))
case 21: RATING(); break;
CASE(22, crossflow_both_mixed_ntu, (a[0], a[1], &out, &r.detail)) CASE(23, crossflow_unmixed_effectiveness_approx, (a[0], a[1], &out, &r.detail))
CASE(24, correction_factor, ((int32_t)a[0], shells, a[1], a[2], &out, &r.detail)) CASE(25, mean_temperature_difference, ((int32_t)a[0], shells, a[1], a[2], a[3], a[4], &out, &r.detail))
CASE(26, ua_from_temperatures, ((int32_t)a[0], shells, a[1], a[2], a[3], a[4], a[5], &out, &r.detail)) CASE(27, ntu, ((int32_t)a[0], shells, a[1], a[2], &out, &r.detail))
CASE(28, size_ua, ((int32_t)a[0], shells, a[1], a[2], a[3], a[4], a[5], &out, &r.detail))
CASE(29, series_counterflow_effectiveness, (a[0], a[1], shells, &out, &r.detail)) CASE(30, series_counterflow_unit_effectiveness, (a[0], a[1], shells, &out, &r.detail))
CASE(31, series_parallel_effectiveness, (a[0], a[1], shells, &out, &r.detail)) CASE(32, series_parallel_unit_effectiveness, (a[0], a[1], shells, &out, &r.detail))
CASE2(33, p_and_r, (a[0], a[1], a[2], a[3], out, &r.detail)) CASE2(34, counterflow_temperatures_at, (a[0], a[1], a[2], a[3], a[4], a[5], out, &r.detail))
CASE2(35, parallel_flow_temperatures_at, (a[0], a[1], a[2], a[3], a[4], a[5], out, &r.detail))
case 36: if (single) PEAK(_f32, rm_hx_peak_f32) else PEAK(, rm_hx_peak) break;
 default: r.detail.code = RM_HX_UNKNOWN_ERROR; } return r; }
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
	var args [8]C.double
	for i, v := range values {
		args[i] = C.double(v)
	}
	var single C.int
	if _, ok := any(values[0]).(float32); ok {
		single = 1
	}
	return C.invoke(C.int(op), single, C.uint32_t(shells), &args[0])
}

func calc[T hthx.Float](op int, shells uint32, values ...T) (T, error) {
	r := invoke(op, shells, values...)
	return T(r.value.duty), statusError(&r.detail)
}

func rated[T hthx.Float](op int, shells uint32, values ...T) (hthx.Rating[T], error) {
	r := invoke(op, shells, values...)
	return hthx.Rating[T]{Duty: T(r.value.duty), THotOut: T(r.value.t_hot_out), TColdOut: T(r.value.t_cold_out)}, statusError(&r.detail)
}

func pair[T hthx.Float](op int, shells uint32, values ...T) ([2]T, error) {
	r := invoke(op, shells, values...)
	return [2]T{T(r.value.duty), T(r.value.t_hot_out)}, statusError(&r.detail)
}

// statusOf returns the Go error of a bare C status code (test hook).
func statusOf(code int32) error {
	var d C.rm_hx_error_detail
	C.status_only(C.int32_t(code), &d)
	return statusError(&d)
}

// Version returns the Rust C library version.
func Version() string { return C.GoString(C.rm_hx_version()) }

// ErrorKind extracts the kind byte from a C status code.
func ErrorKind(code int32) int32 { return int32(C.rm_hx_error_kind(C.int32_t(code))) }

// ErrorKindName returns the stable name of a C status kind.
func ErrorKindName(code int32) string { return C.GoString(C.rm_hx_error_kind_name(C.int32_t(code))) }

// CounterflowEffectiveness calls Rust counterflow_effectiveness.
func CounterflowEffectiveness(n, c float64) (float64, error) { return calc(0, 0, n, c) }

// CounterflowEffectivenessF32 calls Rust counterflow_effectiveness_f32.
func CounterflowEffectivenessF32(n, c float32) (float32, error) { return calc(0, 0, n, c) }

// ParallelFlowEffectiveness calls Rust parallel_flow_effectiveness.
func ParallelFlowEffectiveness(n, c float64) (float64, error) { return calc(1, 0, n, c) }

// ParallelFlowEffectivenessF32 calls Rust parallel_flow_effectiveness_f32.
func ParallelFlowEffectivenessF32(n, c float32) (float32, error) { return calc(1, 0, n, c) }

// PhaseChangeEffectiveness calls Rust phase_change_effectiveness.
func PhaseChangeEffectiveness(n float64) (float64, error) { return calc(2, 0, n) }

// PhaseChangeEffectivenessF32 calls Rust phase_change_effectiveness_f32.
func PhaseChangeEffectivenessF32(n float32) (float32, error) { return calc(2, 0, n) }

// CounterflowNtu calls Rust counterflow_ntu.
func CounterflowNtu(e, c float64) (float64, error) { return calc(3, 0, e, c) }

// CounterflowNtuF32 calls Rust counterflow_ntu_f32.
func CounterflowNtuF32(e, c float32) (float32, error) { return calc(3, 0, e, c) }

// ParallelFlowNtu calls Rust parallel_flow_ntu.
func ParallelFlowNtu(e, c float64) (float64, error) { return calc(4, 0, e, c) }

// ParallelFlowNtuF32 calls Rust parallel_flow_ntu_f32.
func ParallelFlowNtuF32(e, c float32) (float32, error) { return calc(4, 0, e, c) }

// PhaseChangeNtu calls Rust phase_change_ntu.
func PhaseChangeNtu(e float64) (float64, error) { return calc(5, 0, e) }

// PhaseChangeNtuF32 calls Rust phase_change_ntu_f32.
func PhaseChangeNtuF32(e float32) (float32, error) { return calc(5, 0, e) }

// LogMeanTemperatureDifference calls Rust log_mean_temperature_difference.
func LogMeanTemperatureDifference(a, b float64) (float64, error) { return calc(6, 0, a, b) }

// LogMeanTemperatureDifferenceF32 calls Rust log_mean_temperature_difference_f32.
func LogMeanTemperatureDifferenceF32(a, b float32) (float32, error) { return calc(6, 0, a, b) }

// CounterflowLmtd calls Rust counterflow_lmtd.
func CounterflowLmtd(hi, ho, ci, co float64) (float64, error) { return calc(7, 0, hi, ho, ci, co) }

// CounterflowLmtdF32 calls Rust counterflow_lmtd_f32.
func CounterflowLmtdF32(hi, ho, ci, co float32) (float32, error) { return calc(7, 0, hi, ho, ci, co) }

// ParallelFlowLmtd calls Rust parallel_flow_lmtd.
func ParallelFlowLmtd(hi, ho, ci, co float64) (float64, error) { return calc(8, 0, hi, ho, ci, co) }

// ParallelFlowLmtdF32 calls Rust parallel_flow_lmtd_f32.
func ParallelFlowLmtdF32(hi, ho, ci, co float32) (float32, error) { return calc(8, 0, hi, ho, ci, co) }

// CrossflowUnmixedEffectiveness calls Rust crossflow_unmixed_effectiveness.
func CrossflowUnmixedEffectiveness(n, c float64) (float64, error) { return calc(9, 0, n, c) }

// CrossflowUnmixedEffectivenessF32 calls Rust crossflow_unmixed_effectiveness_f32.
func CrossflowUnmixedEffectivenessF32(n, c float32) (float32, error) { return calc(9, 0, n, c) }

// CrossflowCmaxMixedEffectiveness calls Rust crossflow_cmax_mixed_effectiveness.
func CrossflowCmaxMixedEffectiveness(n, c float64) (float64, error) { return calc(10, 0, n, c) }

// CrossflowCmaxMixedEffectivenessF32 calls Rust crossflow_cmax_mixed_effectiveness_f32.
func CrossflowCmaxMixedEffectivenessF32(n, c float32) (float32, error) { return calc(10, 0, n, c) }

// CrossflowCminMixedEffectiveness calls Rust crossflow_cmin_mixed_effectiveness.
func CrossflowCminMixedEffectiveness(n, c float64) (float64, error) { return calc(11, 0, n, c) }

// CrossflowCminMixedEffectivenessF32 calls Rust crossflow_cmin_mixed_effectiveness_f32.
func CrossflowCminMixedEffectivenessF32(n, c float32) (float32, error) { return calc(11, 0, n, c) }

// CrossflowBothMixedEffectiveness calls Rust crossflow_both_mixed_effectiveness.
func CrossflowBothMixedEffectiveness(n, c float64) (float64, error) { return calc(12, 0, n, c) }

// CrossflowBothMixedEffectivenessF32 calls Rust crossflow_both_mixed_effectiveness_f32.
func CrossflowBothMixedEffectivenessF32(n, c float32) (float32, error) { return calc(12, 0, n, c) }

// CrossflowCmaxMixedNtu calls Rust crossflow_cmax_mixed_ntu.
func CrossflowCmaxMixedNtu(e, c float64) (float64, error) { return calc(13, 0, e, c) }

// CrossflowCmaxMixedNtuF32 calls Rust crossflow_cmax_mixed_ntu_f32.
func CrossflowCmaxMixedNtuF32(e, c float32) (float32, error) { return calc(13, 0, e, c) }

// CrossflowCminMixedNtu calls Rust crossflow_cmin_mixed_ntu.
func CrossflowCminMixedNtu(e, c float64) (float64, error) { return calc(14, 0, e, c) }

// CrossflowCminMixedNtuF32 calls Rust crossflow_cmin_mixed_ntu_f32.
func CrossflowCminMixedNtuF32(e, c float32) (float32, error) { return calc(14, 0, e, c) }

// CrossflowUnmixedNtu calls Rust crossflow_unmixed_ntu.
func CrossflowUnmixedNtu(e, c float64) (float64, error) { return calc(15, 0, e, c) }

// CrossflowUnmixedNtuF32 calls Rust crossflow_unmixed_ntu_f32.
func CrossflowUnmixedNtuF32(e, c float32) (float32, error) { return calc(15, 0, e, c) }

// ShellTubeEffectiveness calls Rust shell_tube_effectiveness.
func ShellTubeEffectiveness(n, c float64, s uint32) (float64, error) { return calc(16, s, n, c) }

// ShellTubeEffectivenessF32 calls Rust shell_tube_effectiveness_f32.
func ShellTubeEffectivenessF32(n, c float32, s uint32) (float32, error) { return calc(16, s, n, c) }

// ShellTubeNtu calls Rust shell_tube_ntu.
func ShellTubeNtu(e, c float64, s uint32) (float64, error) { return calc(17, s, e, c) }

// ShellTubeNtuF32 calls Rust shell_tube_ntu_f32.
func ShellTubeNtuF32(e, c float32, s uint32) (float32, error) { return calc(17, s, e, c) }

// ShellTubeCorrectionFactor calls Rust shell_tube_correction_factor.
func ShellTubeCorrectionFactor(p, r float64, s uint32) (float64, error) { return calc(18, s, p, r) }

// ShellTubeCorrectionFactorF32 calls Rust shell_tube_correction_factor_f32.
func ShellTubeCorrectionFactorF32(p, r float32, s uint32) (float32, error) { return calc(18, s, p, r) }

// ShellTubeMaxP calls Rust shell_tube_max_p.
func ShellTubeMaxP(r float64, s uint32) (float64, error) { return calc(19, s, r) }

// ShellTubeMaxPF32 calls Rust shell_tube_max_p_f32.
func ShellTubeMaxPF32(r float32, s uint32) (float32, error) { return calc(19, s, r) }

// Effectiveness calls Rust effectiveness.
func Effectiveness(a hthx.Arrangement, n, c float64) (float64, error) {
	return calc(20, a.ShellPasses, float64(a.Kind), n, c)
}

// EffectivenessF32 calls Rust effectiveness_f32.
func EffectivenessF32(a hthx.Arrangement, n, c float32) (float32, error) {
	return calc(20, a.ShellPasses, float32(a.Kind), n, c)
}

// Rate calls Rust rate.
func Rate(a hthx.Arrangement, hi, ci, ch, cc, ua float64) (hthx.Rating[float64], error) {
	return rated(21, a.ShellPasses, float64(a.Kind), hi, ci, ch, cc, ua)
}

// RateF32 calls Rust rate_f32.
func RateF32(a hthx.Arrangement, hi, ci, ch, cc, ua float32) (hthx.Rating[float32], error) {
	return rated(21, a.ShellPasses, float32(a.Kind), hi, ci, ch, cc, ua)
}

// CrossflowBothMixedNtu calls Rust crossflow_both_mixed_ntu.
func CrossflowBothMixedNtu(e, c float64) (float64, error) {
	return calc(22, 0, e, c)
}

// CrossflowBothMixedNtuF32 calls Rust crossflow_both_mixed_ntu_f32.
func CrossflowBothMixedNtuF32(e, c float32) (float32, error) {
	return calc(22, 0, e, c)
}

// CrossflowUnmixedEffectivenessApprox calls Rust crossflow_unmixed_effectiveness_approx.
func CrossflowUnmixedEffectivenessApprox(n, c float64) (float64, error) {
	return calc(23, 0, n, c)
}

// CrossflowUnmixedEffectivenessApproxF32 calls Rust crossflow_unmixed_effectiveness_approx_f32.
func CrossflowUnmixedEffectivenessApproxF32(n, c float32) (float32, error) {
	return calc(23, 0, n, c)
}

// CorrectionFactor calls Rust correction_factor.
func CorrectionFactor(a hthx.Arrangement, p, r float64) (float64, error) {
	return calc(24, a.ShellPasses, float64(a.Kind), p, r)
}

// CorrectionFactorF32 calls Rust correction_factor_f32.
func CorrectionFactorF32(a hthx.Arrangement, p, r float32) (float32, error) {
	return calc(24, a.ShellPasses, float32(a.Kind), p, r)
}

// MeanTemperatureDifference calls Rust mean_temperature_difference.
func MeanTemperatureDifference(a hthx.Arrangement, hi, ho, ci, co float64) (float64, error) {
	return calc(25, a.ShellPasses, float64(a.Kind), hi, ho, ci, co)
}

// MeanTemperatureDifferenceF32 calls Rust mean_temperature_difference_f32.
func MeanTemperatureDifferenceF32(a hthx.Arrangement, hi, ho, ci, co float32) (float32, error) {
	return calc(25, a.ShellPasses, float32(a.Kind), hi, ho, ci, co)
}

// UaFromTemperatures calls Rust ua_from_temperatures.
func UaFromTemperatures(a hthx.Arrangement, hi, ho, ci, co, duty float64) (float64, error) {
	return calc(26, a.ShellPasses, float64(a.Kind), hi, ho, ci, co, duty)
}

// UaFromTemperaturesF32 calls Rust ua_from_temperatures_f32.
func UaFromTemperaturesF32(a hthx.Arrangement, hi, ho, ci, co, duty float32) (float32, error) {
	return calc(26, a.ShellPasses, float32(a.Kind), hi, ho, ci, co, duty)
}

// Ntu calls Rust ntu.
func Ntu(a hthx.Arrangement, e, c float64) (float64, error) {
	return calc(27, a.ShellPasses, float64(a.Kind), e, c)
}

// NtuF32 calls Rust ntu_f32.
func NtuF32(a hthx.Arrangement, e, c float32) (float32, error) {
	return calc(27, a.ShellPasses, float32(a.Kind), e, c)
}

// SizeUa calls Rust size_ua.
func SizeUa(a hthx.Arrangement, hi, ci, ch, cc, duty float64) (float64, error) {
	return calc(28, a.ShellPasses, float64(a.Kind), hi, ci, ch, cc, duty)
}

// SizeUaF32 calls Rust size_ua_f32.
func SizeUaF32(a hthx.Arrangement, hi, ci, ch, cc, duty float32) (float32, error) {
	return calc(28, a.ShellPasses, float32(a.Kind), hi, ci, ch, cc, duty)
}

// SeriesCounterflowEffectiveness calls Rust series_counterflow_effectiveness.
func SeriesCounterflowEffectiveness(e, c float64, units uint32) (float64, error) {
	return calc(29, units, e, c)
}

// SeriesCounterflowEffectivenessF32 calls Rust series_counterflow_effectiveness_f32.
func SeriesCounterflowEffectivenessF32(e, c float32, units uint32) (float32, error) {
	return calc(29, units, e, c)
}

// SeriesCounterflowUnitEffectiveness calls Rust series_counterflow_unit_effectiveness.
func SeriesCounterflowUnitEffectiveness(e, c float64, units uint32) (float64, error) {
	return calc(30, units, e, c)
}

// SeriesCounterflowUnitEffectivenessF32 calls Rust series_counterflow_unit_effectiveness_f32.
func SeriesCounterflowUnitEffectivenessF32(e, c float32, units uint32) (float32, error) {
	return calc(30, units, e, c)
}

// SeriesParallelEffectiveness calls Rust series_parallel_effectiveness.
func SeriesParallelEffectiveness(e, c float64, units uint32) (float64, error) {
	return calc(31, units, e, c)
}

// SeriesParallelEffectivenessF32 calls Rust series_parallel_effectiveness_f32.
func SeriesParallelEffectivenessF32(e, c float32, units uint32) (float32, error) {
	return calc(31, units, e, c)
}

// SeriesParallelUnitEffectiveness calls Rust series_parallel_unit_effectiveness.
func SeriesParallelUnitEffectiveness(e, c float64, units uint32) (float64, error) {
	return calc(32, units, e, c)
}

// SeriesParallelUnitEffectivenessF32 calls Rust series_parallel_unit_effectiveness_f32.
func SeriesParallelUnitEffectivenessF32(e, c float32, units uint32) (float32, error) {
	return calc(32, units, e, c)
}

// PAndR calls Rust p_and_r.
func PAndR(ti, to, oi, oo float64) ([2]float64, error) {
	return pair(33, 0, ti, to, oi, oo)
}

// PAndRF32 calls Rust p_and_r_f32.
func PAndRF32(ti, to, oi, oo float32) ([2]float32, error) {
	return pair(33, 0, ti, to, oi, oo)
}

// CounterflowTemperaturesAt calls Rust counterflow_temperatures_at.
func CounterflowTemperaturesAt(hi, ci, ch, cc, ua, z float64) ([2]float64, error) {
	return pair(34, 0, hi, ci, ch, cc, ua, z)
}

// CounterflowTemperaturesAtF32 calls Rust counterflow_temperatures_at_f32.
func CounterflowTemperaturesAtF32(hi, ci, ch, cc, ua, z float32) ([2]float32, error) {
	return pair(34, 0, hi, ci, ch, cc, ua, z)
}

// ParallelFlowTemperaturesAt calls Rust parallel_flow_temperatures_at.
func ParallelFlowTemperaturesAt(hi, ci, ch, cc, ua, z float64) ([2]float64, error) {
	return pair(35, 0, hi, ci, ch, cc, ua, z)
}

// ParallelFlowTemperaturesAtF32 calls Rust parallel_flow_temperatures_at_f32.
func ParallelFlowTemperaturesAtF32(hi, ci, ch, cc, ua, z float32) ([2]float32, error) {
	return pair(35, 0, hi, ci, ch, cc, ua, z)
}

// CrossflowBothMixedPeak calls Rust crossflow_both_mixed_peak.
func CrossflowBothMixedPeak(c float64) ([2]float64, error) {
	return pair(36, 0, c)
}

// CrossflowBothMixedPeakF32 calls Rust crossflow_both_mixed_peak_f32.
func CrossflowBothMixedPeakF32(c float32) ([2]float32, error) {
	return pair(36, 0, c)
}
