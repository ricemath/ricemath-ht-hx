//go:build cgo

package hthxcgo

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

type calculation[T hthx.Float] func(string, []T) (T, error)
type pair[T hthx.Float] struct{ goFn, cgoFn calculation[T] }

func functions[T hthx.Float](single bool) map[string]pair[T] {
	result := map[string]pair[T]{}
	result["counterflow_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CounterflowEffectiveness[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["counterflow_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CounterflowEffectivenessF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["counterflow_effectiveness"] = p
	} else {
		p := result["counterflow_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CounterflowEffectiveness(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["counterflow_effectiveness"] = p
	}
	result["parallel_flow_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.ParallelFlowEffectiveness[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["parallel_flow_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ParallelFlowEffectivenessF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["parallel_flow_effectiveness"] = p
	} else {
		p := result["parallel_flow_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ParallelFlowEffectiveness(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["parallel_flow_effectiveness"] = p
	}
	result["phase_change_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) { r, e := hthx.PhaseChangeEffectiveness[T](T(a[0])); return T(r), e },
	}
	if single {
		p := result["phase_change_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) { r, e := PhaseChangeEffectivenessF32(float32(a[0])); return T(r), e }
		result["phase_change_effectiveness"] = p
	} else {
		p := result["phase_change_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) { r, e := PhaseChangeEffectiveness(float64(a[0])); return T(r), e }
		result["phase_change_effectiveness"] = p
	}
	result["counterflow_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) { r, e := hthx.CounterflowNtu[T](T(a[0]), T(a[1])); return T(r), e },
	}
	if single {
		p := result["counterflow_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CounterflowNtuF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["counterflow_ntu"] = p
	} else {
		p := result["counterflow_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) { r, e := CounterflowNtu(float64(a[0]), float64(a[1])); return T(r), e }
		result["counterflow_ntu"] = p
	}
	result["parallel_flow_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) { r, e := hthx.ParallelFlowNtu[T](T(a[0]), T(a[1])); return T(r), e },
	}
	if single {
		p := result["parallel_flow_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ParallelFlowNtuF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["parallel_flow_ntu"] = p
	} else {
		p := result["parallel_flow_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ParallelFlowNtu(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["parallel_flow_ntu"] = p
	}
	result["phase_change_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) { r, e := hthx.PhaseChangeNtu[T](T(a[0])); return T(r), e },
	}
	if single {
		p := result["phase_change_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) { r, e := PhaseChangeNtuF32(float32(a[0])); return T(r), e }
		result["phase_change_ntu"] = p
	} else {
		p := result["phase_change_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) { r, e := PhaseChangeNtu(float64(a[0])); return T(r), e }
		result["phase_change_ntu"] = p
	}
	result["log_mean_temperature_difference"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.LogMeanTemperatureDifference[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["log_mean_temperature_difference"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := LogMeanTemperatureDifferenceF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["log_mean_temperature_difference"] = p
	} else {
		p := result["log_mean_temperature_difference"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := LogMeanTemperatureDifference(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["log_mean_temperature_difference"] = p
	}
	result["counterflow_lmtd"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CounterflowLmtd[T](T(a[0]), T(a[1]), T(a[2]), T(a[3]))
			return T(r), e
		},
	}
	if single {
		p := result["counterflow_lmtd"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CounterflowLmtdF32(float32(a[0]), float32(a[1]), float32(a[2]), float32(a[3]))
			return T(r), e
		}
		result["counterflow_lmtd"] = p
	} else {
		p := result["counterflow_lmtd"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CounterflowLmtd(float64(a[0]), float64(a[1]), float64(a[2]), float64(a[3]))
			return T(r), e
		}
		result["counterflow_lmtd"] = p
	}
	result["parallel_flow_lmtd"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.ParallelFlowLmtd[T](T(a[0]), T(a[1]), T(a[2]), T(a[3]))
			return T(r), e
		},
	}
	if single {
		p := result["parallel_flow_lmtd"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ParallelFlowLmtdF32(float32(a[0]), float32(a[1]), float32(a[2]), float32(a[3]))
			return T(r), e
		}
		result["parallel_flow_lmtd"] = p
	} else {
		p := result["parallel_flow_lmtd"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ParallelFlowLmtd(float64(a[0]), float64(a[1]), float64(a[2]), float64(a[3]))
			return T(r), e
		}
		result["parallel_flow_lmtd"] = p
	}
	result["crossflow_unmixed_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowUnmixedEffectiveness[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_unmixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowUnmixedEffectivenessF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_unmixed_effectiveness"] = p
	} else {
		p := result["crossflow_unmixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowUnmixedEffectiveness(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_unmixed_effectiveness"] = p
	}
	result["crossflow_cmax_mixed_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowCmaxMixedEffectiveness[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_cmax_mixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCmaxMixedEffectivenessF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_cmax_mixed_effectiveness"] = p
	} else {
		p := result["crossflow_cmax_mixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCmaxMixedEffectiveness(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_cmax_mixed_effectiveness"] = p
	}
	result["crossflow_cmin_mixed_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowCminMixedEffectiveness[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_cmin_mixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCminMixedEffectivenessF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_cmin_mixed_effectiveness"] = p
	} else {
		p := result["crossflow_cmin_mixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCminMixedEffectiveness(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_cmin_mixed_effectiveness"] = p
	}
	result["crossflow_both_mixed_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowBothMixedEffectiveness[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_both_mixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowBothMixedEffectivenessF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_both_mixed_effectiveness"] = p
	} else {
		p := result["crossflow_both_mixed_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowBothMixedEffectiveness(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_both_mixed_effectiveness"] = p
	}
	result["crossflow_cmax_mixed_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowCmaxMixedNtu[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_cmax_mixed_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCmaxMixedNtuF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_cmax_mixed_ntu"] = p
	} else {
		p := result["crossflow_cmax_mixed_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCmaxMixedNtu(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_cmax_mixed_ntu"] = p
	}
	result["crossflow_cmin_mixed_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowCminMixedNtu[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_cmin_mixed_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCminMixedNtuF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_cmin_mixed_ntu"] = p
	} else {
		p := result["crossflow_cmin_mixed_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowCminMixedNtu(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_cmin_mixed_ntu"] = p
	}
	result["crossflow_unmixed_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.CrossflowUnmixedNtu[T](T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["crossflow_unmixed_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowUnmixedNtuF32(float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["crossflow_unmixed_ntu"] = p
	} else {
		p := result["crossflow_unmixed_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := CrossflowUnmixedNtu(float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["crossflow_unmixed_ntu"] = p
	}
	result["shell_tube_effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.ShellTubeEffectiveness[T](T(a[0]), T(a[1]), uint32(a[2]))
			return T(r), e
		},
	}
	if single {
		p := result["shell_tube_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeEffectivenessF32(float32(a[0]), float32(a[1]), uint32(a[2]))
			return T(r), e
		}
		result["shell_tube_effectiveness"] = p
	} else {
		p := result["shell_tube_effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeEffectiveness(float64(a[0]), float64(a[1]), uint32(a[2]))
			return T(r), e
		}
		result["shell_tube_effectiveness"] = p
	}
	result["shell_tube_ntu"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.ShellTubeNtu[T](T(a[0]), T(a[1]), uint32(a[2]))
			return T(r), e
		},
	}
	if single {
		p := result["shell_tube_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeNtuF32(float32(a[0]), float32(a[1]), uint32(a[2]))
			return T(r), e
		}
		result["shell_tube_ntu"] = p
	} else {
		p := result["shell_tube_ntu"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeNtu(float64(a[0]), float64(a[1]), uint32(a[2]))
			return T(r), e
		}
		result["shell_tube_ntu"] = p
	}
	result["shell_tube_correction_factor"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.ShellTubeCorrectionFactor[T](T(a[0]), T(a[1]), uint32(a[2]))
			return T(r), e
		},
	}
	if single {
		p := result["shell_tube_correction_factor"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeCorrectionFactorF32(float32(a[0]), float32(a[1]), uint32(a[2]))
			return T(r), e
		}
		result["shell_tube_correction_factor"] = p
	} else {
		p := result["shell_tube_correction_factor"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeCorrectionFactor(float64(a[0]), float64(a[1]), uint32(a[2]))
			return T(r), e
		}
		result["shell_tube_correction_factor"] = p
	}
	result["shell_tube_max_p"] = pair[T]{
		goFn: func(v string, a []T) (T, error) { r, e := hthx.ShellTubeMaxP[T](T(a[0]), uint32(a[1])); return T(r), e },
	}
	if single {
		p := result["shell_tube_max_p"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := ShellTubeMaxPF32(float32(a[0]), uint32(a[1]))
			return T(r), e
		}
		result["shell_tube_max_p"] = p
	} else {
		p := result["shell_tube_max_p"]
		p.cgoFn = func(v string, a []T) (T, error) { r, e := ShellTubeMaxP(float64(a[0]), uint32(a[1])); return T(r), e }
		result["shell_tube_max_p"] = p
	}
	result["effectiveness"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.Effectiveness[T](arrangement(v), T(a[0]), T(a[1]))
			return T(r), e
		},
	}
	if single {
		p := result["effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := EffectivenessF32(arrangement(v), float32(a[0]), float32(a[1]))
			return T(r), e
		}
		result["effectiveness"] = p
	} else {
		p := result["effectiveness"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := Effectiveness(arrangement(v), float64(a[0]), float64(a[1]))
			return T(r), e
		}
		result["effectiveness"] = p
	}
	result["rate"] = pair[T]{
		goFn: func(v string, a []T) (T, error) {
			r, e := hthx.Rate[T](arrangement(v), a[0], a[1], a[2], a[3], a[4])
			return T(ratingField(v, r)), e
		},
	}
	if single {
		p := result["rate"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := RateF32(arrangement(v), float32(a[0]), float32(a[1]), float32(a[2]), float32(a[3]), float32(a[4]))
			return T(ratingField(v, r)), e
		}
		result["rate"] = p
	} else {
		p := result["rate"]
		p.cgoFn = func(v string, a []T) (T, error) {
			r, e := Rate(arrangement(v), float64(a[0]), float64(a[1]), float64(a[2]), float64(a[3]), float64(a[4]))
			return T(ratingField(v, r)), e
		}
		result["rate"] = p
	}
	return result
}

func number(s string) float64 {
	v, e := strconv.ParseFloat(s, 64)
	if e != nil {
		panic(e)
	}
	return v
}
func arrangement(v string) hthx.Arrangement {
	tag, _, _ := strings.Cut(v, "/")
	if n, ok := strings.CutPrefix(tag, "shell_tube_"); ok {
		return hthx.ShellTube(uint32(number(n)))
	}
	return map[string]hthx.Arrangement{"counterflow": hthx.Counterflow(), "parallel_flow": hthx.ParallelFlow(), "crossflow_unmixed": hthx.CrossflowUnmixed(), "crossflow_cmax_mixed": hthx.CrossflowCmaxMixed(), "crossflow_cmin_mixed": hthx.CrossflowCminMixed(), "crossflow_both_mixed": hthx.CrossflowBothMixed()}[tag]
}
func ratingField[T hthx.Float](v string, r hthx.Rating[T]) T {
	_, f, _ := strings.Cut(v, "/")
	switch f {
	case "duty":
		return r.Duty
	case "t_hot_out":
		return r.THotOut
	case "t_cold_out":
		return r.TColdOut
	default:
		panic("unknown rating field: " + f)
	}
}
func errorKey(e error) string {
	var invalid *hthx.InvalidInputError
	var noValue *hthx.NoValueError
	var convergence *hthx.NoConvergenceError
	switch {
	case e == nil:
		return "-"
	case errors.As(e, &invalid):
		return "InvalidInput:" + invalid.Name
	case errors.As(e, &noValue):
		return "NoValue"
	case errors.As(e, &convergence):
		return "NoConvergence"
	default:
		return fmt.Sprint(e)
	}
}

// Given every wrapped fixture row, both implementations meet O and the agreement bound.
func agreement[T hthx.Float](t *testing.T, single bool) {
	file, eps := "values.tsv", 0x1p-52
	if single {
		file, eps = "values_f32.tsv", 0x1p-23
	}
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	funcs := functions[T](single)
	counts := map[string]int{}
	equal, values, errorRows := 0, 0, 0
	for _, row := range table.Rows {
		get := func(c string) string { return row[table.Col(c)] }
		name := get("function")
		p, ok := funcs[name]
		if !ok {
			continue
		}
		counts[name]++
		var a []T
		for _, col := range []string{"a1", "a2", "a3", "a4", "a5"} {
			if v := get(col); v != "-" {
				a = append(a, T(number(v)))
			}
		}
		x, ex := p.goFn(get("variant"), a)
		y, ey := p.cgoFn(get("variant"), a)
		if errorKey(ex) != get("error") || errorKey(ey) != get("error") {
			t.Errorf("%s %s %v: Go %v cgo %v want %s", name, get("variant"), a, ex, ey, get("error"))
			continue
		}
		if ex != nil {
			errorRows++
			continue
		}
		values++
		o, bound := number(get("o")), number(get("k"))*eps*number(get("scale"))
		if !(math.Abs(float64(x)-o) <= bound && math.Abs(float64(y)-o) <= bound && math.Abs(float64(x)-float64(y)) <= 2*bound) {
			t.Errorf("%s %s %v: Go %g cgo %g oracle %g bound %g", name, get("variant"), a, x, y, o, bound)
		}
		same := math.Float64bits(float64(x)) == math.Float64bits(float64(y))
		if single {
			same = math.Float32bits(float32(x)) == math.Float32bits(float32(y))
		}
		if same {
			equal++
		}
	}
	for name := range funcs {
		if counts[name] == 0 {
			t.Errorf("no fixture rows for %s", name)
		}
	}
	t.Logf("%s: equal bits %d/%d value rows; %d error rows; %d functions", file, equal, values, errorRows, len(counts))
}
func TestAgreement(t *testing.T) { agreement[float64](t, false); agreement[float32](t, true) }

// Given eight concurrent callers, each result and typed error belongs to its call.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := 0; i < 8; i++ {
		wg.Add(1)
		go func(i int) {
			defer wg.Done()
			for j := 0; j < 50; j++ {
				n, c := float64(i+1)/3, float64(i)/8
				if i%2 == 1 {
					if i%4 == 1 {
						n = -n
					} else {
						c = -c - 1
					}
				}
				x, ex := hthx.CounterflowEffectiveness(n, c)
				y, ey := CounterflowEffectiveness(n, c)
				if errorKey(ex) != errorKey(ey) || (ex == nil && math.Abs(x-y) > 1e-14) {
					t.Errorf("caller %d: Go %g %v cgo %g %v", i, x, ex, y, ey)
				}
				if ex != nil {
					var gx, cy *hthx.InvalidInputError
					if !errors.As(ex, &gx) || !errors.As(ey, &cy) || gx.Name != cy.Name || cy.Reason == "" {
						t.Errorf("caller %d: typed error mismatch", i)
					}
				}
			}
		}(i)
	}
	wg.Wait()
}

var benchmarkValue float64

func benchmark(b *testing.B, name string, cgo bool) {
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	p := functions[float64](false)[name]
	f := p.goFn
	if cgo {
		f = p.cgoFn
	}
	for _, r := range table.Rows {
		if r[table.Col("function")] == name && r[table.Col("error")] == "-" {
			a := []float64{number(r[table.Col("a1")]), number(r[table.Col("a2")])}
			v := r[table.Col("variant")]
			b.ResetTimer()
			for i := 0; i < b.N; i++ {
				y, e := f(v, a)
				if e != nil {
					b.Fatal(e)
				}
				benchmarkValue = y
			}
			return
		}
	}
	b.Fatal("no good fixture row")
}
func BenchmarkCounterflowEffectivenessGo(b *testing.B) {
	benchmark(b, "counterflow_effectiveness", false)
}
func BenchmarkCounterflowEffectivenessCgo(b *testing.B) {
	benchmark(b, "counterflow_effectiveness", true)
}
func BenchmarkCrossflowCmaxMixedEffectivenessGo(b *testing.B) {
	benchmark(b, "crossflow_cmax_mixed_effectiveness", false)
}
func BenchmarkCrossflowCmaxMixedEffectivenessCgo(b *testing.B) {
	benchmark(b, "crossflow_cmax_mixed_effectiveness", true)
}
