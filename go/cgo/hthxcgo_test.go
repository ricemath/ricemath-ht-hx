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

type (
	calculation[T hthx.Float] func(string, []T) (T, error)
	pair[T hthx.Float]        struct{ goFn, cgoFn calculation[T] }
)

func one[T hthx.Float](single bool, g func(T) (T, error), d func(float64) (float64, error), f func(float32) (float32, error)) pair[T] {
	return pair[T]{func(_ string, a []T) (T, error) { return g(T(a[0])) }, func(_ string, a []T) (T, error) {
		if single {
			v, e := f(float32(a[0]))
			return T(v), e
		}
		v, e := d(float64(a[0]))
		return T(v), e
	}}
}

func two[T hthx.Float](single bool, g func(T, T) (T, error), d func(float64, float64) (float64, error), f func(float32, float32) (float32, error)) pair[T] {
	return pair[T]{func(_ string, a []T) (T, error) { return g(T(a[0]), T(a[1])) }, func(_ string, a []T) (T, error) {
		if single {
			v, e := f(float32(a[0]), float32(a[1]))
			return T(v), e
		}
		v, e := d(float64(a[0]), float64(a[1]))
		return T(v), e
	}}
}

func shell[T hthx.Float](single bool, g func(T, T, uint32) (T, error), d func(float64, float64, uint32) (float64, error), f func(float32, float32, uint32) (float32, error)) pair[T] {
	return pair[T]{func(variant string, a []T) (T, error) { return g(T(a[0]), T(a[1]), uint32(number(variant))) }, func(variant string, a []T) (T, error) {
		if single {
			v, e := f(float32(a[0]), float32(a[1]), uint32(number(variant)))
			return T(v), e
		}
		v, e := d(float64(a[0]), float64(a[1]), uint32(number(variant)))
		return T(v), e
	}}
}

func maxP[T hthx.Float](single bool, g func(T, uint32) (T, error), d func(float64, uint32) (float64, error), f func(float32, uint32) (float32, error)) pair[T] {
	return pair[T]{func(variant string, a []T) (T, error) { return g(T(a[0]), uint32(number(variant))) }, func(variant string, a []T) (T, error) {
		if single {
			v, e := f(float32(a[0]), uint32(number(variant)))
			return T(v), e
		}
		v, e := d(float64(a[0]), uint32(number(variant)))
		return T(v), e
	}}
}

func four[T hthx.Float](single bool, g func(T, T, T, T) (T, error), d func(float64, float64, float64, float64) (float64, error), f func(float32, float32, float32, float32) (float32, error)) pair[T] {
	return pair[T]{func(_ string, a []T) (T, error) { return g(T(a[0]), T(a[1]), T(a[2]), T(a[3])) }, func(_ string, a []T) (T, error) {
		if single {
			v, e := f(float32(a[0]), float32(a[1]), float32(a[2]), float32(a[3]))
			return T(v), e
		}
		v, e := d(float64(a[0]), float64(a[1]), float64(a[2]), float64(a[3]))
		return T(v), e
	}}
}

func functions[T hthx.Float](single bool) map[string]pair[T] {
	return map[string]pair[T]{
		"counterflow_effectiveness":          two(single, hthx.CounterflowEffectiveness[T], CounterflowEffectiveness, CounterflowEffectivenessF32),
		"parallel_flow_effectiveness":        two(single, hthx.ParallelFlowEffectiveness[T], ParallelFlowEffectiveness, ParallelFlowEffectivenessF32),
		"phase_change_effectiveness":         one(single, hthx.PhaseChangeEffectiveness[T], PhaseChangeEffectiveness, PhaseChangeEffectivenessF32),
		"counterflow_ntu":                    two(single, hthx.CounterflowNtu[T], CounterflowNtu, CounterflowNtuF32),
		"parallel_flow_ntu":                  two(single, hthx.ParallelFlowNtu[T], ParallelFlowNtu, ParallelFlowNtuF32),
		"phase_change_ntu":                   one(single, hthx.PhaseChangeNtu[T], PhaseChangeNtu, PhaseChangeNtuF32),
		"log_mean_temperature_difference":    two(single, hthx.LogMeanTemperatureDifference[T], LogMeanTemperatureDifference, LogMeanTemperatureDifferenceF32),
		"counterflow_lmtd":                   four(single, hthx.CounterflowLmtd[T], CounterflowLmtd, CounterflowLmtdF32),
		"parallel_flow_lmtd":                 four(single, hthx.ParallelFlowLmtd[T], ParallelFlowLmtd, ParallelFlowLmtdF32),
		"crossflow_unmixed_effectiveness":    two(single, hthx.CrossflowUnmixedEffectiveness[T], CrossflowUnmixedEffectiveness, CrossflowUnmixedEffectivenessF32),
		"crossflow_cmax_mixed_effectiveness": two(single, hthx.CrossflowCmaxMixedEffectiveness[T], CrossflowCmaxMixedEffectiveness, CrossflowCmaxMixedEffectivenessF32),
		"crossflow_cmin_mixed_effectiveness": two(single, hthx.CrossflowCminMixedEffectiveness[T], CrossflowCminMixedEffectiveness, CrossflowCminMixedEffectivenessF32),
		"crossflow_both_mixed_effectiveness": two(single, hthx.CrossflowBothMixedEffectiveness[T], CrossflowBothMixedEffectiveness, CrossflowBothMixedEffectivenessF32),
		"crossflow_cmax_mixed_ntu":           two(single, hthx.CrossflowCmaxMixedNtu[T], CrossflowCmaxMixedNtu, CrossflowCmaxMixedNtuF32),
		"crossflow_cmin_mixed_ntu":           two(single, hthx.CrossflowCminMixedNtu[T], CrossflowCminMixedNtu, CrossflowCminMixedNtuF32),
		"crossflow_unmixed_ntu":              two(single, hthx.CrossflowUnmixedNtu[T], CrossflowUnmixedNtu, CrossflowUnmixedNtuF32),
		"shell_tube_effectiveness":           shell(single, hthx.ShellTubeEffectiveness[T], ShellTubeEffectiveness, ShellTubeEffectivenessF32),
		"shell_tube_ntu":                     shell(single, hthx.ShellTubeNtu[T], ShellTubeNtu, ShellTubeNtuF32),
		"shell_tube_correction_factor":       shell(single, hthx.ShellTubeCorrectionFactor[T], ShellTubeCorrectionFactor, ShellTubeCorrectionFactorF32),
		"shell_tube_max_p":                   maxP(single, hthx.ShellTubeMaxP[T], ShellTubeMaxP, ShellTubeMaxPF32),
		"effectiveness": {func(v string, a []T) (T, error) { return hthx.Effectiveness(arrangement(v), a[0], a[1]) }, func(v string, a []T) (T, error) {
			if single {
				r, e := EffectivenessF32(arrangement(v), float32(a[0]), float32(a[1]))
				return T(r), e
			}
			r, e := Effectiveness(arrangement(v), float64(a[0]), float64(a[1]))
			return T(r), e
		}},
		"rate": {func(v string, a []T) (T, error) {
			r, e := hthx.Rate(arrangement(v), a[0], a[1], a[2], a[3], a[4])
			return ratingField(v, r), e
		}, func(v string, a []T) (T, error) {
			if single {
				r, e := RateF32(arrangement(v), float32(a[0]), float32(a[1]), float32(a[2]), float32(a[3]), float32(a[4]))
				return T(ratingField(v, r)), e
			}
			r, e := Rate(arrangement(v), float64(a[0]), float64(a[1]), float64(a[2]), float64(a[3]), float64(a[4]))
			return T(ratingField(v, r)), e
		}},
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

func rowArgs[T hthx.Float](get func(string) string) []T {
	var a []T
	for _, col := range []string{"a1", "a2", "a3", "a4", "a5"} {
		if v := get(col); v != "-" {
			a = append(a, T(number(v)))
		}
	}
	return a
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
		a := rowArgs[T](get)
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

// Given C metadata and encoded positions, names and kind bytes stay stable.
func TestMetadata(t *testing.T) {
	if Version() != hthx.Version {
		t.Fatalf("version: %s", Version())
	}
	for kind, name := range []string{"ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"} {
		code := int32(kind + 256*3)
		if ErrorKind(code) != int32(kind) || ErrorKindName(code) != name {
			t.Errorf("metadata code %d", code)
		}
	}
	if ErrorKindName(255) != "unknown" {
		t.Fatal("unknown status name")
	}
}

// Given dispatch arguments, C argument positions preserve the Rust input names.
func TestDispatchInputNames(t *testing.T) {
	for _, tc := range []struct {
		a    hthx.Arrangement
		n, c float64
		name string
	}{
		{hthx.Arrangement{Kind: 255}, 1, 0.5, "arrangement"},
		{hthx.ShellTube(0), 1, 0.5, "shell_passes"},
		{hthx.Counterflow(), -1, 0.5, "ntu"},
		{hthx.Counterflow(), 1, -1, "cr"},
	} {
		_, e := Effectiveness(tc.a, tc.n, tc.c)
		var invalid *hthx.InvalidInputError
		if !errors.As(e, &invalid) || invalid.Name != tc.name || invalid.Reason == "" {
			t.Errorf("%+v: %v", tc, e)
		}
		_, e = EffectivenessF32(tc.a, float32(tc.n), float32(tc.c))
		if !errors.As(e, &invalid) || invalid.Name != tc.name {
			t.Errorf("f32 %+v: %v", tc, e)
		}
	}
}
