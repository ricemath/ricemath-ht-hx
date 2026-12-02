package hthx

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestCrossflowUnmixedEffectivenessReplay(t *testing.T) {
	unmixedReplay[float64](t)
	unmixedReplay[float32](t)
}

func unmixedReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay2(t, "crossflow_unmixed_effectiveness", CrossflowUnmixedEffectiveness[T])
	require(t, r.Rows == 152 && r.ErrorRows == 8, r)
}

func TestCrossflowUnmixedEffectivenessRouteP(t *testing.T) {
	unmixedProperties[float64](t)
	unmixedProperties[float32](t)
}

func unmixedProperties[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []T{0, 1e-7, 0.1, 1, 4, 30, 1e6} {
		require(t, must(CrossflowUnmixedEffectiveness(n, 0)) == -expM1(-n), n)
	}
	for _, cr := range []T{0.2, 0.6, 1} {
		for _, n := range []T{0.1, 1, 4, 30} {
			e := must(CrossflowUnmixedEffectiveness(n, cr))
			// Independent closed forms bound the exact crossflow series.
			parallel := -expM1(-(n * (1 + cr))) / (1 + cr)
			counter := n / (1 + n)
			if cr != 1 {
				a := -expM1(-(n * (1 - cr)))
				counter = a / (T(cr*a) + (1 - cr))
			}
			require(t, e >= parallel && e <= counter, n, cr, e)
		}
		e := must(CrossflowUnmixedEffectiveness(T(1e-7), cr))
		require(t, abs(e-T(1e-7)) <= T(1e-6)*T(1e-7), e)
	}
	e := must(CrossflowUnmixedEffectiveness(T(1e6), T(1)))
	require(t, e < 1 && e > T(0.999), e)
	_, err := CrossflowUnmixedEffectiveness(T(2e6), T(1))
	require(t, errorKey(err) == "InvalidInput:ntu", err)
}

func TestCrossflowUnmixedEffectivenessInputChecks(t *testing.T) {
	for _, c := range []struct {
		n, cr float64
		name  string
	}{
		{2e6, math.NaN(), "ntu"},
		{0, math.NaN(), "cr"},
		{0, -0.1, "cr"},
		{math.Inf(1), 0, "ntu"},
		{-1, math.NaN(), "ntu"},
		{math.NaN(), 0, "ntu"},
		{1, 1.1, "cr"},
	} {
		_, err := CrossflowUnmixedEffectiveness(c.n, c.cr)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, c, err)
	}
	require(t, must(CrossflowUnmixedEffectiveness(0.0, 1.0)) == 0, "zero f64")
	require(t, must(CrossflowUnmixedEffectiveness(float32(0), float32(1))) == 0, "zero f32")
}

func TestCrossflowUnmixedEffectivenessPoissonWindows(t *testing.T) {
	for _, z := range []float64{0.5, 100} {
		lo, hi, r, total := poissonWindow(z)
		require(t, r > 0 && total > 1, z, r, total)
		if z < 1 {
			require(t, lo == 0 && hi > 0, lo, hi)
		} else {
			require(t, lo < 100 && hi > 100 && hi-lo < 300, lo, hi)
		}
	}
}

func TestCrossflowUnmixedEffectivenessApprox(t *testing.T) {
	unmixedApprox[float64](t)
	unmixedApprox[float32](t)
}

func unmixedApprox[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []T{0, 1e-8, 0.1, 0.5, 1, 2, 5, 10, 20, 50} {
		require(t, must(CrossflowUnmixedEffectivenessApprox(n, 0)) == -expM1(-n), n)
		for _, cr := range []T{0.1, 0.5, 1} {
			e := must(CrossflowUnmixedEffectivenessApprox(n, cr))
			exact := must(CrossflowUnmixedEffectiveness(n, cr))
			require(t, e >= 0 && e <= 1 && abs(e-exact) < 0.04, n, cr, e, exact)
		}
	}
	for _, c := range [][2]T{{T(math.NaN()), T(math.NaN())}, {0, T(math.NaN())}, {-1, 0}, {0, 2}} {
		_, err := CrossflowUnmixedEffectivenessApprox(c[0], c[1])
		name := "cr"
		if !isFinite(c[0]) || c[0] < 0 {
			name = "ntu"
		}
		require(t, errorKey(err) == "InvalidInput:"+name, c, err)
	}
	require(t, must(CrossflowUnmixedEffectivenessApprox(T(2e6), T(0))) == 1, "approx has no NTU cap")
}

func TestCrossflowUnmixedEffectivenessApproxReplay(t *testing.T) {
	unmixedApproxReplay[float64](t)
	unmixedApproxReplay[float32](t)
}

func unmixedApproxReplay[T Float](t *testing.T) {
	t.Helper()
	file := "../tests/data/crossflow_approximation.tsv"
	if is32[T]() {
		file = "../tests/data/crossflow_approximation_f32.tsv"
	}
	table := must(fixture.Read(file))
	report := replayReport{}
	for _, row := range table.Rows {
		get := func(name string) string { return row[table.Col(name)] }
		n, cr := T(num(get("a1"))), T(num(get("a2")))
		got, err := CrossflowUnmixedEffectivenessApprox(n, cr)
		report.Rows++
		require(t, errorKey(err) == get("error"), row, err)
		if err != nil {
			report.ErrorRows++
			continue
		}
		oracle, exact := num(get("o")), num(get("x"))
		bound := num(get("k")) * eps[T]() * math.Abs(oracle)
		require(t, math.Abs(float64(got)-oracle) <= bound, n, cr, got, oracle, bound)
		require(t, math.Abs(float64(got)-exact) <= 0.04, n, cr, got, exact)
		report.XRows++
	}
	require(t, report.Rows == 68 && report.ErrorRows == 2 && report.XRows == 66, report)
	t.Logf("%s crossflow_unmixed_effectiveness_approx: %+v", file, report)
}
