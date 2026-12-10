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
		"counterflow_effectiveness": {hthx.CounterflowEffectiveness[T], CounterflowEffectiveness, CounterflowEffectivenessF32}, "parallel_flow_effectiveness": {hthx.ParallelFlowEffectiveness[T], ParallelFlowEffectiveness, ParallelFlowEffectivenessF32},
		"phase_change_effectiveness": {hthx.PhaseChangeEffectiveness[T], PhaseChangeEffectiveness, PhaseChangeEffectivenessF32}, "counterflow_ntu": {hthx.CounterflowNtu[T], CounterflowNtu, CounterflowNtuF32},
		"parallel_flow_ntu": {hthx.ParallelFlowNtu[T], ParallelFlowNtu, ParallelFlowNtuF32}, "phase_change_ntu": {hthx.PhaseChangeNtu[T], PhaseChangeNtu, PhaseChangeNtuF32},
		"log_mean_temperature_difference": {hthx.LogMeanTemperatureDifference[T], LogMeanTemperatureDifference, LogMeanTemperatureDifferenceF32}, "counterflow_lmtd": {hthx.CounterflowLmtd[T], CounterflowLmtd, CounterflowLmtdF32},
		"parallel_flow_lmtd": {hthx.ParallelFlowLmtd[T], ParallelFlowLmtd, ParallelFlowLmtdF32}, "crossflow_unmixed_effectiveness": {hthx.CrossflowUnmixedEffectiveness[T], CrossflowUnmixedEffectiveness, CrossflowUnmixedEffectivenessF32},
		"crossflow_cmax_mixed_effectiveness": {hthx.CrossflowCmaxMixedEffectiveness[T], CrossflowCmaxMixedEffectiveness, CrossflowCmaxMixedEffectivenessF32}, "crossflow_cmin_mixed_effectiveness": {hthx.CrossflowCminMixedEffectiveness[T], CrossflowCminMixedEffectiveness, CrossflowCminMixedEffectivenessF32},
		"crossflow_both_mixed_effectiveness": {hthx.CrossflowBothMixedEffectiveness[T], CrossflowBothMixedEffectiveness, CrossflowBothMixedEffectivenessF32}, "crossflow_cmax_mixed_ntu": {hthx.CrossflowCmaxMixedNtu[T], CrossflowCmaxMixedNtu, CrossflowCmaxMixedNtuF32},
		"crossflow_cmin_mixed_ntu": {hthx.CrossflowCminMixedNtu[T], CrossflowCminMixedNtu, CrossflowCminMixedNtuF32}, "crossflow_unmixed_ntu": {hthx.CrossflowUnmixedNtu[T], CrossflowUnmixedNtu, CrossflowUnmixedNtuF32},
		"shell_tube_effectiveness": {hthx.ShellTubeEffectiveness[T], ShellTubeEffectiveness, ShellTubeEffectivenessF32}, "shell_tube_ntu": {hthx.ShellTubeNtu[T], ShellTubeNtu, ShellTubeNtuF32},
		"shell_tube_correction_factor": {hthx.ShellTubeCorrectionFactor[T], ShellTubeCorrectionFactor, ShellTubeCorrectionFactorF32}, "shell_tube_max_p": {hthx.ShellTubeMaxP[T], ShellTubeMaxP, ShellTubeMaxPF32},
		"effectiveness": {hthx.Effectiveness[T], Effectiveness, EffectivenessF32}, "rate": {hthx.Rate[T], Rate, RateF32},
	}
}

func must[T any](v T, e error) T {
	if e != nil {
		panic(e)
	}
	return v
}
func number(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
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
		err, ok := out[1].Interface().(error)
		if !ok {
			panic("second result is not an error")
		}
		return 0, err
	}
	if out[0].Kind() == reflect.Struct {
		_, field, _ := strings.Cut(get("variant"), "/")
		out[0] = out[0].FieldByName(map[string]string{"duty": "Duty", "t_hot_out": "THotOut", "t_cold_out": "TColdOut"}[field])
	}
	return out[0].Float(), nil
}

// Given every fixture row and eight concurrent callers, each call meets its oracle and agreement bounds.
func agreement[T hthx.Float](t *testing.T, file string, eps float64, precision int) {
	table := must(fixture.Read("../../tests/fixtures/" + file))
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

func benchmark(b *testing.B, index int) {
	name := []string{"counterflow_effectiveness", "crossflow_cmax_mixed_effectiveness"}[index/2]
	f := []func(float64, float64) (float64, error){hthx.CounterflowEffectiveness[float64], CounterflowEffectiveness, hthx.CrossflowCmaxMixedEffectiveness[float64], CrossflowCmaxMixedEffectiveness}[index]
	table := must(fixture.Read("../../tests/fixtures/values.tsv"))
	for _, r := range table.Rows {
		if r[table.Col("function")] != name || r[table.Col("error")] != "-" {
			continue
		}
		n, c := number(r[table.Col("a1")]), number(r[table.Col("a2")])
		b.ResetTimer()
		for i := 0; i < b.N; i++ {
			benchmarkValue = must(f(n, c))
		}
		return
	}
	b.Fatal("no good fixture row")
}

func BenchmarkCounterflowEffectivenessGo(b *testing.B)         { benchmark(b, 0) }
func BenchmarkCounterflowEffectivenessCgo(b *testing.B)        { benchmark(b, 1) }
func BenchmarkCrossflowCmaxMixedEffectivenessGo(b *testing.B)  { benchmark(b, 2) }
func BenchmarkCrossflowCmaxMixedEffectivenessCgo(b *testing.B) { benchmark(b, 3) }

// near reports whether two results agree to rel times their size (two NaNs also agree).
func near(x, y, rel float64) bool {
	if math.IsNaN(x) || math.IsNaN(y) {
		return math.IsNaN(x) && math.IsNaN(y)
	}
	return math.Abs(x-y) <= rel*math.Max(1, math.Max(math.Abs(x), math.Abs(y)))
}

type result = func() ([]float64, error)

func one(v float64, e error) ([]float64, error)    { return []float64{v}, e }
func one32(v float32, e error) ([]float64, error)  { return []float64{float64(v)}, e }
func two(v [2]float64, e error) ([]float64, error) { return v[:], e }
func two32(v [2]float32, e error) ([]float64, error) {
	return []float64{float64(v[0]), float64(v[1])}, e
}

// Given the 15 functions that the fixtures do not hold, when Go and cgo are called at the same
// points (f64 and f32, all 7 arrangement codes), then both give the same error kind and near values.
func TestNoFixtureFunctions(t *testing.T) {
	kinds := []hthx.Arrangement{hthx.Counterflow(), hthx.ParallelFlow(), hthx.ShellTube(2), hthx.CrossflowUnmixed(), hthx.CrossflowCmaxMixed(), hthx.CrossflowCminMixed(), hthx.CrossflowBothMixed()}
	cases := map[string][][3]result{}
	add := func(name string, goF, cgoF, cgoF32 result) {
		cases[name] = append(cases[name], [3]result{goF, cgoF, cgoF32})
	}
	for _, x := range []float64{0.1, 0.5, 0.9} {
		f := float32(x)
		add("crossflow_both_mixed_ntu", func() ([]float64, error) { return one(hthx.CrossflowBothMixedNtu(x/2, x)) }, func() ([]float64, error) { return one(CrossflowBothMixedNtu(x/2, x)) }, func() ([]float64, error) { return one32(CrossflowBothMixedNtuF32(f/2, f)) })
		add("crossflow_unmixed_effectiveness_approx", func() ([]float64, error) { return one(hthx.CrossflowUnmixedEffectivenessApprox(4*x, x)) }, func() ([]float64, error) { return one(CrossflowUnmixedEffectivenessApprox(4*x, x)) }, func() ([]float64, error) { return one32(CrossflowUnmixedEffectivenessApproxF32(4*f, f)) })
		add("crossflow_both_mixed_peak", func() ([]float64, error) { return two(hthx.CrossflowBothMixedPeak(x)) }, func() ([]float64, error) { return two(CrossflowBothMixedPeak(x)) }, func() ([]float64, error) { return two32(CrossflowBothMixedPeakF32(f)) })
		add("p_and_r", func() ([]float64, error) { return two(hthx.PAndR(20, 20+40*x, 100, 90)) }, func() ([]float64, error) { return two(PAndR(20, 20+40*x, 100, 90)) }, func() ([]float64, error) { return two32(PAndRF32(20, 20+40*f, 100, 90)) })
		add("counterflow_temperatures_at", func() ([]float64, error) { return two(hthx.CounterflowTemperaturesAt(100, 20, 2, 3, 4, x)) }, func() ([]float64, error) { return two(CounterflowTemperaturesAt(100, 20, 2, 3, 4, x)) }, func() ([]float64, error) { return two32(CounterflowTemperaturesAtF32(100, 20, 2, 3, 4, f)) })
		add("parallel_flow_temperatures_at", func() ([]float64, error) { return two(hthx.ParallelFlowTemperaturesAt(100, 20, 2, 3, 4, x)) }, func() ([]float64, error) { return two(ParallelFlowTemperaturesAt(100, 20, 2, 3, 4, x)) }, func() ([]float64, error) { return two32(ParallelFlowTemperaturesAtF32(100, 20, 2, 3, 4, f)) })
		for _, u := range []uint32{0, 1, 3} {
			add("series_counterflow_effectiveness", func() ([]float64, error) { return one(hthx.SeriesCounterflowEffectiveness(x, 0.5, u)) }, func() ([]float64, error) { return one(SeriesCounterflowEffectiveness(x, 0.5, u)) }, func() ([]float64, error) { return one32(SeriesCounterflowEffectivenessF32(f, 0.5, u)) })
			add("series_counterflow_unit_effectiveness", func() ([]float64, error) { return one(hthx.SeriesCounterflowUnitEffectiveness(x, 0.5, u)) }, func() ([]float64, error) { return one(SeriesCounterflowUnitEffectiveness(x, 0.5, u)) }, func() ([]float64, error) { return one32(SeriesCounterflowUnitEffectivenessF32(f, 0.5, u)) })
			add("series_parallel_effectiveness", func() ([]float64, error) { return one(hthx.SeriesParallelEffectiveness(x/2, 0.5, u)) }, func() ([]float64, error) { return one(SeriesParallelEffectiveness(x/2, 0.5, u)) }, func() ([]float64, error) { return one32(SeriesParallelEffectivenessF32(f/2, 0.5, u)) })
			add("series_parallel_unit_effectiveness", func() ([]float64, error) { return one(hthx.SeriesParallelUnitEffectiveness(x/2, 0.5, u)) }, func() ([]float64, error) { return one(SeriesParallelUnitEffectiveness(x/2, 0.5, u)) }, func() ([]float64, error) { return one32(SeriesParallelUnitEffectivenessF32(f/2, 0.5, u)) })
		}
		for _, a := range kinds {
			add("correction_factor", func() ([]float64, error) { return one(hthx.CorrectionFactor(a, x/2, 0.5)) }, func() ([]float64, error) { return one(CorrectionFactor(a, x/2, 0.5)) }, func() ([]float64, error) { return one32(CorrectionFactorF32(a, f/2, 0.5)) })
			add("mean_temperature_difference", func() ([]float64, error) { return one(hthx.MeanTemperatureDifference(a, 100, 60+20*x, 20, 40)) }, func() ([]float64, error) { return one(MeanTemperatureDifference(a, 100, 60+20*x, 20, 40)) }, func() ([]float64, error) { return one32(MeanTemperatureDifferenceF32(a, 100, 60+20*f, 20, 40)) })
			add("ua_from_temperatures", func() ([]float64, error) { return one(hthx.UaFromTemperatures(a, 100, 60+20*x, 20, 40, 40)) }, func() ([]float64, error) { return one(UaFromTemperatures(a, 100, 60+20*x, 20, 40, 40)) }, func() ([]float64, error) { return one32(UaFromTemperaturesF32(a, 100, 60+20*f, 20, 40, 40)) })
			add("ntu", func() ([]float64, error) { return one(hthx.Ntu(a, x/2, 0.5)) }, func() ([]float64, error) { return one(Ntu(a, x/2, 0.5)) }, func() ([]float64, error) { return one32(NtuF32(a, f/2, 0.5)) })
			add("size_ua", func() ([]float64, error) { return one(hthx.SizeUa(a, 100, 20, 2, 3, 80*x)) }, func() ([]float64, error) { return one(SizeUa(a, 100, 20, 2, 3, 80*x)) }, func() ([]float64, error) { return one32(SizeUaF32(a, 100, 20, 2, 3, 80*f)) })
		}
	}
	if len(cases) != 15 {
		t.Fatalf("%d functions, want 15", len(cases))
	}
	if values := compareCases(t, cases); values < 100 {
		t.Errorf("only %d value calls", values)
	}
}

// compareCases calls each Go, cgo and cgo f32 triple, checks that they agree, and gives the
// number of calls that returned a value.
func compareCases(t *testing.T, cases map[string][][3]result) int {
	t.Helper()
	values := 0
	for name, list := range cases {
		for i, c := range list {
			x, ex := c[0]()
			y, ey := c[1]()
			z, ez := c[2]()
			if reflect.TypeOf(ex) != reflect.TypeOf(ey) || reflect.TypeOf(ex) != reflect.TypeOf(ez) {
				t.Errorf("%s %d: Go %v cgo %v cgo f32 %v", name, i, ex, ey, ez)
				continue
			}
			if ex == nil {
				values++
			}
			for j := range x {
				if ex == nil && (!near(x[j], y[j], 1e-12) || !near(x[j], z[j], 1e-4)) {
					t.Errorf("%s %d: Go %v cgo %v cgo f32 %v", name, i, x, y, z)
				}
			}
		}
	}
	return values
}

// Given each C status kind, when cgo maps it, then it gives the Go error of that kind.
func TestStatusKinds(t *testing.T) {
	if statusOf(0) != nil {
		t.Error("ok gives an error")
	}
	for code, want := range map[int32]error{1: hthx.ErrInvalidInput, 2: hthx.ErrNoValue, 3: hthx.ErrNoConvergence} {
		if err := statusOf(code + 256); !errors.Is(err, want) {
			t.Errorf("code %d: %v", code, err)
		}
	}
	for code, name := range map[int32]string{4: "null_pointer", 5: "panic", 6: "unknown_error"} {
		if err := statusOf(code); err == nil || !strings.Contains(err.Error(), name) || ErrorKindName(code) != name {
			t.Errorf("code %d: %v", code, err)
		}
	}
}
