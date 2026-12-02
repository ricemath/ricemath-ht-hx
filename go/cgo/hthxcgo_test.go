//go:build cgo

package hthxcgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"sync/atomic"
	"testing"

	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func functions[T hthx.Float]() map[string][3]any {
	return map[string][3]any{
		"counterflow_effectiveness":          {hthx.CounterflowEffectiveness[T], CounterflowEffectiveness, CounterflowEffectivenessF32},
		"parallel_flow_effectiveness":        {hthx.ParallelFlowEffectiveness[T], ParallelFlowEffectiveness, ParallelFlowEffectivenessF32},
		"phase_change_effectiveness":         {hthx.PhaseChangeEffectiveness[T], PhaseChangeEffectiveness, PhaseChangeEffectivenessF32},
		"counterflow_ntu":                    {hthx.CounterflowNtu[T], CounterflowNtu, CounterflowNtuF32},
		"parallel_flow_ntu":                  {hthx.ParallelFlowNtu[T], ParallelFlowNtu, ParallelFlowNtuF32},
		"phase_change_ntu":                   {hthx.PhaseChangeNtu[T], PhaseChangeNtu, PhaseChangeNtuF32},
		"log_mean_temperature_difference":    {hthx.LogMeanTemperatureDifference[T], LogMeanTemperatureDifference, LogMeanTemperatureDifferenceF32},
		"counterflow_lmtd":                   {hthx.CounterflowLmtd[T], CounterflowLmtd, CounterflowLmtdF32},
		"parallel_flow_lmtd":                 {hthx.ParallelFlowLmtd[T], ParallelFlowLmtd, ParallelFlowLmtdF32},
		"crossflow_unmixed_effectiveness":    {hthx.CrossflowUnmixedEffectiveness[T], CrossflowUnmixedEffectiveness, CrossflowUnmixedEffectivenessF32},
		"crossflow_cmax_mixed_effectiveness": {hthx.CrossflowCmaxMixedEffectiveness[T], CrossflowCmaxMixedEffectiveness, CrossflowCmaxMixedEffectivenessF32},
		"crossflow_cmin_mixed_effectiveness": {hthx.CrossflowCminMixedEffectiveness[T], CrossflowCminMixedEffectiveness, CrossflowCminMixedEffectivenessF32},
		"crossflow_both_mixed_effectiveness": {hthx.CrossflowBothMixedEffectiveness[T], CrossflowBothMixedEffectiveness, CrossflowBothMixedEffectivenessF32},
		"crossflow_cmax_mixed_ntu":           {hthx.CrossflowCmaxMixedNtu[T], CrossflowCmaxMixedNtu, CrossflowCmaxMixedNtuF32},
		"crossflow_cmin_mixed_ntu":           {hthx.CrossflowCminMixedNtu[T], CrossflowCminMixedNtu, CrossflowCminMixedNtuF32},
		"crossflow_unmixed_ntu":              {hthx.CrossflowUnmixedNtu[T], CrossflowUnmixedNtu, CrossflowUnmixedNtuF32},
		"shell_tube_effectiveness":           {hthx.ShellTubeEffectiveness[T], ShellTubeEffectiveness, ShellTubeEffectivenessF32},
		"shell_tube_ntu":                     {hthx.ShellTubeNtu[T], ShellTubeNtu, ShellTubeNtuF32},
		"shell_tube_correction_factor":       {hthx.ShellTubeCorrectionFactor[T], ShellTubeCorrectionFactor, ShellTubeCorrectionFactorF32},
		"shell_tube_max_p":                   {hthx.ShellTubeMaxP[T], ShellTubeMaxP, ShellTubeMaxPF32},
		"effectiveness":                      {hthx.Effectiveness[T], Effectiveness, EffectivenessF32},
		"rate":                               {hthx.Rate[T], Rate, RateF32},
	}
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

// call adapts all argument shapes for replay, outside benchmark timing.
func call(fn any, get func(string) string) (float64, error) {
	f := reflect.ValueOf(fn)
	args := make([]reflect.Value, f.Type().NumIn())
	j := 1
	for i := range args {
		typ := f.Type().In(i)
		if typ == reflect.TypeFor[hthx.Arrangement]() {
			args[i] = reflect.ValueOf(arrangement(get("variant")))
			continue
		}
		col := "a" + strconv.Itoa(j)
		if typ.Kind() == reflect.Uint32 {
			col = "variant"
		} else {
			j++
		}
		args[i] = reflect.ValueOf(number(get(col))).Convert(typ)
	}
	out := f.Call(args)
	if !out[1].IsNil() {
		return 0, out[1].Interface().(error)
	}
	if out[0].Kind() == reflect.Struct {
		_, field, _ := strings.Cut(get("variant"), "/")
		out[0] = out[0].FieldByName(map[string]string{"duty": "Duty", "t_hot_out": "THotOut", "t_cold_out": "TColdOut"}[field])
	}
	return out[0].Float(), nil
}

// Given every fixture row and eight concurrent callers, each call meets its oracle and agreement bounds.
func agreement[T hthx.Float](t *testing.T, file string, eps float64, precision int) {
	table, err := fixture.Read("../../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	funcs := functions[T]()
	var equal, values atomic.Int64
	var wg sync.WaitGroup
	for worker := 0; worker < 8; worker++ {
		wg.Add(1)
		go func(worker int) {
			defer wg.Done()
			for i := worker; i < len(table.Rows); i += 8 {
				get := func(c string) string { return table.Rows[i][table.Col(c)] }
				f, ok := funcs[get("function")]
				if !ok {
					continue
				}
				x, ex := call(f[0], get)
				y, ey := call(f[precision], get)
				var gx, cy *hthx.InvalidInputError
				invalid := errors.As(ex, &gx)
				if reflect.TypeOf(ex) != reflect.TypeOf(ey) || (ex == nil) != (get("error") == "-") || invalid && (!errors.As(ey, &cy) || gx.Name != cy.Name || cy.Reason == "") {
					t.Errorf("row %d: Go %v cgo %v", i, ex, ey)
					continue
				}
				if ex != nil {
					continue
				}
				o, bound := number(get("o")), number(get("k"))*eps*number(get("scale"))
				if !(math.Abs(x-o) <= bound && math.Abs(y-o) <= bound && math.Abs(x-y) <= 2*bound) {
					t.Errorf("row %d: Go %g cgo %g oracle %g bound %g", i, x, y, o, bound)
				}
				values.Add(1)
				if math.Float64bits(x) == math.Float64bits(y) {
					equal.Add(1)
				}
			}
		}(worker)
	}
	wg.Wait()
	t.Logf("%s: equal bits %d/%d value rows", file, equal.Load(), values.Load())
}

func TestAgreement(t *testing.T) {
	agreement[float64](t, "values.tsv", 0x1p-52, 1)
	agreement[float32](t, "values_f32.tsv", 0x1p-23, 2)
}

var benchmarkValue float64

func benchmark(b *testing.B, name string, f func(float64, float64) (float64, error)) {
	table, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		b.Fatal(err)
	}
	for _, r := range table.Rows {
		if r[table.Col("function")] != name || r[table.Col("error")] != "-" {
			continue
		}
		n, c := number(r[table.Col("a1")]), number(r[table.Col("a2")])
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			v, e := f(n, c)
			if e != nil {
				b.Fatal(e)
			}
			benchmarkValue = v
		}
		return
	}
	b.Fatal("no good fixture row")
}

func BenchmarkCounterflowEffectivenessGo(b *testing.B) {
	benchmark(b, "counterflow_effectiveness", hthx.CounterflowEffectiveness[float64])
}

func BenchmarkCounterflowEffectivenessCgo(b *testing.B) {
	benchmark(b, "counterflow_effectiveness", CounterflowEffectiveness)
}

func BenchmarkCrossflowCmaxMixedEffectivenessGo(b *testing.B) {
	benchmark(b, "crossflow_cmax_mixed_effectiveness", hthx.CrossflowCmaxMixedEffectiveness[float64])
}

func BenchmarkCrossflowCmaxMixedEffectivenessCgo(b *testing.B) {
	benchmark(b, "crossflow_cmax_mixed_effectiveness", CrossflowCmaxMixedEffectiveness)
}
