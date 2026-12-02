//go:build cgo

package hthxcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm
#include "ricemath_hx.h"
*/
import "C"

import (
	"fmt"
	"strings"

	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
)

// statusError copies the caller-owned record before it leaves the C boundary.
// The encoded position is a C argument position, including arrangement shell counts.
func statusError(code C.int32_t, d *C.rm_hx_error_detail, names string) error {
	if code == 0 {
		return nil
	}
	reason := C.GoString(&d.reason[0])
	switch C.rm_hx_error_kind(code) {
	case C.RM_HX_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if name == "" {
			position := int(code)/256 - 1
			for i, field := range strings.Fields(names) {
				if i == position {
					name = field
					break
				}
			}
		}
		return &hthx.InvalidInputError{Name: name, Reason: reason}
	case C.RM_HX_NO_VALUE:
		return &hthx.NoValueError{Reason: reason}
	case C.RM_HX_NO_CONVERGENCE:
		return &hthx.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("hthxcgo: status %d (%s): %s", int32(code), C.GoString(C.rm_hx_error_kind_name(code)), reason)
	}
}

// Version returns the Rust C library version.
func Version() string { return C.GoString(C.rm_hx_version()) }

// ErrorKind extracts the kind byte from a C status code.
func ErrorKind(code int32) int32 { return int32(C.rm_hx_error_kind(C.int32_t(code))) }

// ErrorKindName returns the stable name of a C status kind.
func ErrorKindName(code int32) string { return C.GoString(C.rm_hx_error_kind_name(C.int32_t(code))) }

// scalar owns the output and detail for one scalar C call in either precision.
func scalar[CFloat ~float32 | ~float64, GoFloat hthx.Float](names string, invoke func(*CFloat, *C.rm_hx_error_detail) C.int32_t) (GoFloat, error) {
	var out CFloat
	var detail C.rm_hx_error_detail
	code := invoke(&out, &detail)
	return GoFloat(out), statusError(code, &detail, names)
}

// rating owns the separate C rating layout and caller-owned error record.
func rating[CResult any, GoFloat hthx.Float](invoke func(*CResult, *C.rm_hx_error_detail) C.int32_t, convert func(CResult) hthx.Rating[GoFloat]) (hthx.Rating[GoFloat], error) {
	var out CResult
	var detail C.rm_hx_error_detail
	code := invoke(&out, &detail)
	return convert(out), statusError(code, &detail, "arrangement shell_passes t_hot_in t_cold_in c_hot c_cold ua")
}

// CounterflowEffectiveness calls the Rust counterflow_effectiveness function.
func CounterflowEffectiveness(ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_counterflow_effectiveness(C.double(ntu), C.double(cr), out, detail)
	})
}

// CounterflowEffectivenessF32 calls the Rust counterflow_effectiveness function at float32 precision.
func CounterflowEffectivenessF32(ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_counterflow_effectiveness_f32(C.float(ntu), C.float(cr), out, detail)
	})
}

// ParallelFlowEffectiveness calls the Rust parallel_flow_effectiveness function.
func ParallelFlowEffectiveness(ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_parallel_flow_effectiveness(C.double(ntu), C.double(cr), out, detail)
	})
}

// ParallelFlowEffectivenessF32 calls the Rust parallel_flow_effectiveness function at float32 precision.
func ParallelFlowEffectivenessF32(ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_parallel_flow_effectiveness_f32(C.float(ntu), C.float(cr), out, detail)
	})
}

// PhaseChangeEffectiveness calls the Rust phase_change_effectiveness function.
func PhaseChangeEffectiveness(ntu float64) (float64, error) {
	return scalar[C.double, float64]("ntu", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_phase_change_effectiveness(C.double(ntu), out, detail)
	})
}

// PhaseChangeEffectivenessF32 calls the Rust phase_change_effectiveness function at float32 precision.
func PhaseChangeEffectivenessF32(ntu float32) (float32, error) {
	return scalar[C.float, float32]("ntu", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_phase_change_effectiveness_f32(C.float(ntu), out, detail)
	})
}

// CounterflowNtu calls the Rust counterflow_ntu function.
func CounterflowNtu(effectiveness float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("effectiveness cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_counterflow_ntu(C.double(effectiveness), C.double(cr), out, detail)
	})
}

// CounterflowNtuF32 calls the Rust counterflow_ntu function at float32 precision.
func CounterflowNtuF32(effectiveness float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("effectiveness cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_counterflow_ntu_f32(C.float(effectiveness), C.float(cr), out, detail)
	})
}

// ParallelFlowNtu calls the Rust parallel_flow_ntu function.
func ParallelFlowNtu(effectiveness float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("effectiveness cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_parallel_flow_ntu(C.double(effectiveness), C.double(cr), out, detail)
	})
}

// ParallelFlowNtuF32 calls the Rust parallel_flow_ntu function at float32 precision.
func ParallelFlowNtuF32(effectiveness float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("effectiveness cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_parallel_flow_ntu_f32(C.float(effectiveness), C.float(cr), out, detail)
	})
}

// PhaseChangeNtu calls the Rust phase_change_ntu function.
func PhaseChangeNtu(effectiveness float64) (float64, error) {
	return scalar[C.double, float64]("effectiveness", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_phase_change_ntu(C.double(effectiveness), out, detail)
	})
}

// PhaseChangeNtuF32 calls the Rust phase_change_ntu function at float32 precision.
func PhaseChangeNtuF32(effectiveness float32) (float32, error) {
	return scalar[C.float, float32]("effectiveness", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_phase_change_ntu_f32(C.float(effectiveness), out, detail)
	})
}

// LogMeanTemperatureDifference calls the Rust log_mean_temperature_difference function.
func LogMeanTemperatureDifference(dtA float64, dtB float64) (float64, error) {
	return scalar[C.double, float64]("dt_a dt_b", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_log_mean_temperature_difference(C.double(dtA), C.double(dtB), out, detail)
	})
}

// LogMeanTemperatureDifferenceF32 calls the Rust log_mean_temperature_difference function at float32 precision.
func LogMeanTemperatureDifferenceF32(dtA float32, dtB float32) (float32, error) {
	return scalar[C.float, float32]("dt_a dt_b", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_log_mean_temperature_difference_f32(C.float(dtA), C.float(dtB), out, detail)
	})
}

// CounterflowLmtd calls the Rust counterflow_lmtd function.
func CounterflowLmtd(tHotIn float64, tHotOut float64, tColdIn float64, tColdOut float64) (float64, error) {
	return scalar[C.double, float64]("t_hot_in t_hot_out t_cold_in t_cold_out", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_counterflow_lmtd(C.double(tHotIn), C.double(tHotOut), C.double(tColdIn), C.double(tColdOut), out, detail)
	})
}

// CounterflowLmtdF32 calls the Rust counterflow_lmtd function at float32 precision.
func CounterflowLmtdF32(tHotIn float32, tHotOut float32, tColdIn float32, tColdOut float32) (float32, error) {
	return scalar[C.float, float32]("t_hot_in t_hot_out t_cold_in t_cold_out", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_counterflow_lmtd_f32(C.float(tHotIn), C.float(tHotOut), C.float(tColdIn), C.float(tColdOut), out, detail)
	})
}

// ParallelFlowLmtd calls the Rust parallel_flow_lmtd function.
func ParallelFlowLmtd(tHotIn float64, tHotOut float64, tColdIn float64, tColdOut float64) (float64, error) {
	return scalar[C.double, float64]("t_hot_in t_hot_out t_cold_in t_cold_out", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_parallel_flow_lmtd(C.double(tHotIn), C.double(tHotOut), C.double(tColdIn), C.double(tColdOut), out, detail)
	})
}

// ParallelFlowLmtdF32 calls the Rust parallel_flow_lmtd function at float32 precision.
func ParallelFlowLmtdF32(tHotIn float32, tHotOut float32, tColdIn float32, tColdOut float32) (float32, error) {
	return scalar[C.float, float32]("t_hot_in t_hot_out t_cold_in t_cold_out", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_parallel_flow_lmtd_f32(C.float(tHotIn), C.float(tHotOut), C.float(tColdIn), C.float(tColdOut), out, detail)
	})
}

// CrossflowUnmixedEffectiveness calls the Rust crossflow_unmixed_effectiveness function.
func CrossflowUnmixedEffectiveness(ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_unmixed_effectiveness(C.double(ntu), C.double(cr), out, detail)
	})
}

// CrossflowUnmixedEffectivenessF32 calls the Rust crossflow_unmixed_effectiveness function at float32 precision.
func CrossflowUnmixedEffectivenessF32(ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_unmixed_effectiveness_f32(C.float(ntu), C.float(cr), out, detail)
	})
}

// CrossflowCmaxMixedEffectiveness calls the Rust crossflow_cmax_mixed_effectiveness function.
func CrossflowCmaxMixedEffectiveness(ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmax_mixed_effectiveness(C.double(ntu), C.double(cr), out, detail)
	})
}

// CrossflowCmaxMixedEffectivenessF32 calls the Rust crossflow_cmax_mixed_effectiveness function at float32 precision.
func CrossflowCmaxMixedEffectivenessF32(ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmax_mixed_effectiveness_f32(C.float(ntu), C.float(cr), out, detail)
	})
}

// CrossflowCminMixedEffectiveness calls the Rust crossflow_cmin_mixed_effectiveness function.
func CrossflowCminMixedEffectiveness(ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmin_mixed_effectiveness(C.double(ntu), C.double(cr), out, detail)
	})
}

// CrossflowCminMixedEffectivenessF32 calls the Rust crossflow_cmin_mixed_effectiveness function at float32 precision.
func CrossflowCminMixedEffectivenessF32(ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmin_mixed_effectiveness_f32(C.float(ntu), C.float(cr), out, detail)
	})
}

// CrossflowBothMixedEffectiveness calls the Rust crossflow_both_mixed_effectiveness function.
func CrossflowBothMixedEffectiveness(ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_both_mixed_effectiveness(C.double(ntu), C.double(cr), out, detail)
	})
}

// CrossflowBothMixedEffectivenessF32 calls the Rust crossflow_both_mixed_effectiveness function at float32 precision.
func CrossflowBothMixedEffectivenessF32(ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_both_mixed_effectiveness_f32(C.float(ntu), C.float(cr), out, detail)
	})
}

// CrossflowCmaxMixedNtu calls the Rust crossflow_cmax_mixed_ntu function.
func CrossflowCmaxMixedNtu(effectiveness float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("effectiveness cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmax_mixed_ntu(C.double(effectiveness), C.double(cr), out, detail)
	})
}

// CrossflowCmaxMixedNtuF32 calls the Rust crossflow_cmax_mixed_ntu function at float32 precision.
func CrossflowCmaxMixedNtuF32(effectiveness float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("effectiveness cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmax_mixed_ntu_f32(C.float(effectiveness), C.float(cr), out, detail)
	})
}

// CrossflowCminMixedNtu calls the Rust crossflow_cmin_mixed_ntu function.
func CrossflowCminMixedNtu(effectiveness float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("effectiveness cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmin_mixed_ntu(C.double(effectiveness), C.double(cr), out, detail)
	})
}

// CrossflowCminMixedNtuF32 calls the Rust crossflow_cmin_mixed_ntu function at float32 precision.
func CrossflowCminMixedNtuF32(effectiveness float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("effectiveness cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_cmin_mixed_ntu_f32(C.float(effectiveness), C.float(cr), out, detail)
	})
}

// CrossflowUnmixedNtu calls the Rust crossflow_unmixed_ntu function.
func CrossflowUnmixedNtu(effectiveness float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("effectiveness cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_unmixed_ntu(C.double(effectiveness), C.double(cr), out, detail)
	})
}

// CrossflowUnmixedNtuF32 calls the Rust crossflow_unmixed_ntu function at float32 precision.
func CrossflowUnmixedNtuF32(effectiveness float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("effectiveness cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_crossflow_unmixed_ntu_f32(C.float(effectiveness), C.float(cr), out, detail)
	})
}

// ShellTubeEffectiveness calls the Rust shell_tube_effectiveness function.
func ShellTubeEffectiveness(ntu float64, cr float64, shellPasses uint32) (float64, error) {
	return scalar[C.double, float64]("ntu cr shell_passes", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_effectiveness(C.double(ntu), C.double(cr), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeEffectivenessF32 calls the Rust shell_tube_effectiveness function at float32 precision.
func ShellTubeEffectivenessF32(ntu float32, cr float32, shellPasses uint32) (float32, error) {
	return scalar[C.float, float32]("ntu cr shell_passes", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_effectiveness_f32(C.float(ntu), C.float(cr), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeNtu calls the Rust shell_tube_ntu function.
func ShellTubeNtu(effectiveness float64, cr float64, shellPasses uint32) (float64, error) {
	return scalar[C.double, float64]("effectiveness cr shell_passes", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_ntu(C.double(effectiveness), C.double(cr), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeNtuF32 calls the Rust shell_tube_ntu function at float32 precision.
func ShellTubeNtuF32(effectiveness float32, cr float32, shellPasses uint32) (float32, error) {
	return scalar[C.float, float32]("effectiveness cr shell_passes", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_ntu_f32(C.float(effectiveness), C.float(cr), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeCorrectionFactor calls the Rust shell_tube_correction_factor function.
func ShellTubeCorrectionFactor(p float64, r float64, shellPasses uint32) (float64, error) {
	return scalar[C.double, float64]("p r shell_passes", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_correction_factor(C.double(p), C.double(r), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeCorrectionFactorF32 calls the Rust shell_tube_correction_factor function at float32 precision.
func ShellTubeCorrectionFactorF32(p float32, r float32, shellPasses uint32) (float32, error) {
	return scalar[C.float, float32]("p r shell_passes", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_correction_factor_f32(C.float(p), C.float(r), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeMaxP calls the Rust shell_tube_max_p function.
func ShellTubeMaxP(r float64, shellPasses uint32) (float64, error) {
	return scalar[C.double, float64]("r shell_passes", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_max_p(C.double(r), C.uint32_t(shellPasses), out, detail)
	})
}

// ShellTubeMaxPF32 calls the Rust shell_tube_max_p function at float32 precision.
func ShellTubeMaxPF32(r float32, shellPasses uint32) (float32, error) {
	return scalar[C.float, float32]("r shell_passes", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_shell_tube_max_p_f32(C.float(r), C.uint32_t(shellPasses), out, detail)
	})
}

// Effectiveness calls the Rust effectiveness function.
func Effectiveness(arrangement hthx.Arrangement, ntu float64, cr float64) (float64, error) {
	return scalar[C.double, float64]("arrangement shell_passes ntu cr", func(out *C.double, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_effectiveness(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.double(ntu), C.double(cr), out, detail)
	})
}

// EffectivenessF32 calls the Rust effectiveness function at float32 precision.
func EffectivenessF32(arrangement hthx.Arrangement, ntu float32, cr float32) (float32, error) {
	return scalar[C.float, float32]("arrangement shell_passes ntu cr", func(out *C.float, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_effectiveness_f32(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.float(ntu), C.float(cr), out, detail)
	})
}

// Rate calls the Rust rate function.
func Rate(arrangement hthx.Arrangement, tHotIn float64, tColdIn float64, cHot float64, cCold float64, ua float64) (hthx.Rating[float64], error) {
	return rating(func(out *C.rm_hx_rating, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_rate(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.double(tHotIn), C.double(tColdIn), C.double(cHot), C.double(cCold), C.double(ua), out, detail)
	}, func(out C.rm_hx_rating) hthx.Rating[float64] {
		return hthx.Rating[float64]{Duty: float64(out.duty), THotOut: float64(out.t_hot_out), TColdOut: float64(out.t_cold_out)}
	})
}

// RateF32 calls the Rust rate function at float32 precision.
func RateF32(arrangement hthx.Arrangement, tHotIn float32, tColdIn float32, cHot float32, cCold float32, ua float32) (hthx.Rating[float32], error) {
	return rating(func(out *C.rm_hx_rating_f32, detail *C.rm_hx_error_detail) C.int32_t {
		return C.rm_hx_rate_f32(C.int32_t(arrangement.Kind), C.uint32_t(arrangement.ShellPasses), C.float(tHotIn), C.float(tColdIn), C.float(cHot), C.float(cCold), C.float(ua), out, detail)
	}, func(out C.rm_hx_rating_f32) hthx.Rating[float32] {
		return hthx.Rating[float32]{Duty: float32(out.duty), THotOut: float32(out.t_hot_out), TColdOut: float32(out.t_cold_out)}
	})
}
