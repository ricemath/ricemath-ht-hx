package hthx

import (
	"errors"
	"math"
	"testing"
)

func TestCrossflowReplay(t *testing.T) { mixedReplay[float64](t); mixedReplay[float32](t) }
func mixedReplay[T Float](t *testing.T) {
	t.Helper()
	names := []string{"cmax_mixed_effectiveness", "cmin_mixed_effectiveness", "both_mixed_effectiveness", "cmax_mixed_ntu", "cmin_mixed_ntu"}
	fs := []func(T, T) (T, error){CrossflowCmaxMixedEffectiveness[T], CrossflowCminMixedEffectiveness[T], CrossflowBothMixedEffectiveness[T], CrossflowCmaxMixedNtu[T], CrossflowCminMixedNtu[T]}
	counts := [][2]int{{151, 7}, {151, 7}, {151, 7}, {134, 26}, {132, 17}}
	if is32[T]() {
		counts[3] = [2]int{116, 26}
		counts[4] = [2]int{124, 19}
	}
	for i, f := range fs {
		r := replay2(t, "crossflow_"+names[i], f)
		if r.Rows != counts[i][0] || r.ErrorRows != counts[i][1] {
			t.Fatal(r)
		}
	}
	file := "both_mixed_inverse.tsv"
	if is32[T]() {
		file = "both_mixed_inverse_f32.tsv"
	}
	total := 0
	for _, name := range []string{"crossflow_both_mixed_peak", "crossflow_both_mixed_ntu"} {
		r := replayFile[T](t, "../tests/data/"+file, name, func(_ string, a []T) (T, error) {
			if len(a) == 1 {
				p, e := CrossflowBothMixedPeak(a[0])
				return p[0], e
			}
			return CrossflowBothMixedNtu(a[0], a[1])
		})
		total += r.Rows
	}
	if total != 87 {
		t.Fatal(total)
	}
}

func TestCrossflowProperties(t *testing.T) {
	for _, n := range []float64{0.01, 1, 5} {
		for _, f := range []func(float64, float64) (float64, error){CrossflowCmaxMixedEffectiveness[float64], CrossflowCminMixedEffectiveness[float64], CrossflowBothMixedEffectiveness[float64]} {
			y, e := f(n, 0)
			if e != nil || !near(y, -math.Expm1(-n), 4) {
				t.Fatal(n, y, e)
			}
		}
	}
}

func TestCrossflowEqualCapacityRates(t *testing.T) {
	for _, n := range []float64{1e-9, 0.01, 0.125, 1, 5, 1e4} {
		a, _ := CrossflowCmaxMixedEffectiveness(n, 1)
		b, _ := CrossflowCminMixedEffectiveness(n, 1)
		if !near(a, b, 4) {
			t.Fatal(n, a, b)
		}
	}
}

func TestCrossflowOneMixedInverseRoundTrips(t *testing.T) {
	for _, cr := range []float64{0, 0.4, 1} {
		for _, n := range []float64{1e-5, 0.7, 3} {
			a, _ := CrossflowCmaxMixedEffectiveness(n, cr)
			b, _ := CrossflowCminMixedEffectiveness(n, cr)
			x, e := CrossflowCmaxMixedNtu(a, cr)
			y, d := CrossflowCminMixedNtu(b, cr)
			if e != nil || d != nil || math.Abs(x-n) > 1e-9*n || math.Abs(y-n) > 1e-9*n {
				t.Fatal(n, cr, x, y, e, d)
			}
		}
	}
}

func TestCrossflowBothMixedEffectivenessSmallNtuAndSeriesSwitch(t *testing.T) {
	tiny, _ := CrossflowBothMixedEffectiveness(1e-9, 0.5)
	below, _ := CrossflowBothMixedEffectiveness(0.124, 0.5)
	at, _ := CrossflowBothMixedEffectiveness(0.125, 0.5)
	if math.Abs(tiny-1e-9) > 1e-17 || math.Abs(at-below) >= 0.01 {
		t.Fatal(tiny, below, at)
	}
	if _, e := CrossflowCmaxMixedNtu(0.9, 1); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
}

func TestCrossflowBothMixedNtuAndPeakProperties(t *testing.T) {
	bothProperties[float64](t)
	bothProperties[float32](t)
	for _, cr := range []float64{math.SmallestNonzeroFloat64, 0x1p-1022, 1e-100} {
		p, e := CrossflowBothMixedPeak(cr)
		if e != nil || !isFinite(p[0]) || p[0] <= 2 || p[1] > 1 {
			t.Fatal(p, e)
		}
	}
}

func bothProperties[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []float64{0.1, 0.25, 0.5, 0.75, 0.9, 1} {
		cr := T(c)
		p, err := CrossflowBothMixedPeak(cr)
		if err != nil {
			t.Fatal(err)
		}
		for _, factor := range []T{0.9, 1.1} {
			y, e := CrossflowBothMixedEffectiveness(p[0]*factor, cr)
			if e != nil || y > p[1] {
				t.Fatal(p, y, e)
			}
		}
		target := p[0] * 0.5
		y, _ := CrossflowBothMixedEffectiveness(target, cr)
		n, e := CrossflowBothMixedNtu(y, cr)
		if e != nil || !near(n, target, 256) {
			t.Fatal(n, target, e)
		}
		if _, e = CrossflowBothMixedNtu(p[1], cr); !errors.Is(e, ErrNoValue) {
			t.Fatal(e)
		}
		if n, e = CrossflowBothMixedNtu(T(0), cr); n != 0 || e != nil {
			t.Fatal(n, e)
		}
	}
	if _, e := CrossflowBothMixedPeak(T(0)); !errors.Is(e, ErrNoValue) {
		t.Fatal(e)
	}
	for _, b := range []float64{-1, 2, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, a := CrossflowBothMixedPeak(T(b))
		_, d := CrossflowBothMixedNtu(T(b), T(0.5))
		_, e := CrossflowBothMixedNtu(T(0.5), T(b))
		if a == nil || d == nil || e == nil {
			t.Fatal(b)
		}
	}
}
