package hthx

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestCounterflowEffectivenessReplay(t *testing.T) {
	flowReplay[float64](t)
	flowReplay[float32](t)
}

func flowReplay[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name         string
		f            func(T, T) (T, error)
		rows, errors int
	}{
		{"counterflow_effectiveness", CounterflowEffectiveness[T], 151, 7},
		{"parallel_flow_effectiveness", ParallelFlowEffectiveness[T], 151, 7},
		{"phase_change_effectiveness", func(n, _ T) (T, error) { return PhaseChangeEffectiveness(n) }, 19, 3},
	} {
		r := replay(t, c.name, func(_ string, a []T) (T, error) {
			if len(a) == 1 {
				return c.f(a[0], 0)
			}
			return c.f(a[0], a[1])
		})
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors, c.name, r)
	}
}

func TestCounterflowEffectivenessLargeNtuAndErrors(t *testing.T) {
	require(t, must(CounterflowEffectiveness(math.MaxFloat64, 0.5)) == 1, "large counterflow")
	require(t, must(CounterflowEffectiveness(float32(math.MaxFloat32), 1)) == 1, "large f32")
	require(t, near(must(ParallelFlowEffectiveness(math.MaxFloat64, 1)), 0.5, 2), "large parallel")
	for _, c := range []struct {
		f     func(float64, float64) (float64, error)
		n, cr float64
		name  string
	}{
		{CounterflowEffectiveness[float64], -1, 2, "ntu"},
		{CounterflowEffectiveness[float64], math.NaN(), 2, "ntu"},
		{CounterflowEffectiveness[float64], math.Inf(1), 2, "ntu"},
		{CounterflowEffectiveness[float64], 1, 2, "cr"},
		{ParallelFlowEffectiveness[float64], 1, math.NaN(), "cr"},
		{ParallelFlowEffectiveness[float64], 1, 1.5, "cr"},
	} {
		_, err := c.f(c.n, c.cr)
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, c, err)
	}
	_, err := PhaseChangeEffectiveness(math.NaN())
	require(t, errorKey(err) == "InvalidInput:ntu", err)
}

func TestCounterflowTemperaturesAtRowsRoutePAndErrors(t *testing.T) {
	profileReplay[float64](t, "../tests/data/flow_profiles.tsv")
	profileReplay[float32](t, "../tests/data/flow_profiles_f32.tsv")
}

func profileReplay[T Float](t *testing.T, file string) {
	t.Helper()
	table := must(fixture.Read(file))
	counts := [2]int{}
	report := replayReport{}
	for _, row := range table.Rows {
		get := func(c string) string { return row[table.Col(c)] }
		i := 0
		f := CounterflowTemperaturesAt[T]
		if get("function") == "parallel_flow_temperatures_at" {
			i = 1
			f = ParallelFlowTemperaturesAt[T]
		}
		y, err := f(T(num(get("a1"))), T(num(get("a2"))), T(num(get("a3"))), T(num(get("a4"))), T(num(get("a5"))), T(num(get("a6"))))
		report.Rows++
		require(t, errorKey(err) == get("error"), row, err)
		if err != nil {
			report.ErrorRows++
			continue
		}
		counts[i]++
		bound := num(get("k")) * eps[T]() * num(get("scale"))
		for j, c := range []struct{ o, x string }{{"o_h", "x_h"}, {"o_c", "x_c"}} {
			o, x := num(get(c.o)), num(get(c.x))
			v := float64(y[j])
			require(t, math.Abs(v-o) <= bound && math.Abs(v-x) <= bound+math.Abs(x-o), row, y)
			report.XRows++
		}
	}
	require(t, report.Rows == 146 && counts == [2]int{64, 64}, report, counts)
	t.Logf("%s: %+v", file, report)
}

