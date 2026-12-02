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

func TestCounterflowEffectivenessBoundsContinuityAndSmallNtu(t *testing.T) {
	for _, c := range []float64{0, 0.1, 0.5, 0.9, 1 - 0x1p-20, 1} {
		for _, n := range []float64{1e-6, 0.1, 0.7, 1, 3, 12, 60} {
			cf := must(CounterflowEffectiveness(n, c))
			pf := must(ParallelFlowEffectiveness(n, c))
			require(t, cf >= 0 && cf <= 1 && pf <= cf*(1+4*eps[float64]()) && pf <= 1/(1+c)*(1+4*eps[float64]()), n, c)
			at := must(CounterflowEffectiveness(n, 1))
			nearby := must(CounterflowEffectiveness(n, 1-1e-9))
			require(t, near(at, n/(1+n), 2) && math.Abs(nearby-at) <= 1e-8*at, n)
		}
		for _, f := range []func(float64, float64) (float64, error){CounterflowEffectiveness[float64], ParallelFlowEffectiveness[float64]} {
			require(t, math.Abs(must(f(1e-9, c))-1e-9) <= 4e-18, c)
			require(t, must(f(0, c)) == 0, c)
		}
	}
	for _, n := range []float64{1e-9, 0.3, 2, 40} {
		p := must(PhaseChangeEffectiveness(n))
		require(t, must(CounterflowEffectiveness(n, 0)) == p && must(ParallelFlowEffectiveness(n, 0)) == p, n)
	}
}

func TestCounterflowEffectivenessF32AgreesWithF64(t *testing.T) {
	for _, c := range []float32{0, 0.25, 0.75, 1} {
		for _, n := range []float32{0, 0.01, 0.5, 2, 9} {
			for _, pair := range [][2]float64{
				{float64(must(CounterflowEffectiveness(n, c))), must(CounterflowEffectiveness(float64(n), float64(c)))},
				{float64(must(ParallelFlowEffectiveness(n, c))), must(ParallelFlowEffectiveness(float64(n), float64(c)))},
				{float64(must(PhaseChangeEffectiveness(n))), must(PhaseChangeEffectiveness(float64(n)))},
			} {
				require(t, math.Abs(pair[0]-pair[1]) <= 16*eps[float32]()*pair[1], n, c, pair)
			}
		}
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
	profileProperties[float64](t)
	profileProperties[float32](t)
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

func profileProperties[T Float](t *testing.T) {
	t.Helper()
	for i, f := range []func(T, T, T, T, T, T) ([2]T, error){CounterflowTemperaturesAt[T], ParallelFlowTemperaturesAt[T]} {
		arr := []Arrangement{Counterflow(), ParallelFlow()}[i]
		for _, c := range [][2]T{{1, 1}, {1, 2}, {2, 1}} {
			for _, ua := range []T{0.5, 3, 30} {
				r := must(Rate(arr, T(100), 20, c[0], c[1], ua))
				at := func(z T) [2]T { return must(f(100, 20, c[0], c[1], ua, z)) }
				prev := at(0)
				require(t, abs(prev[0]-100) <= 1e-3, i, prev)
				sign := T(1)
				inlet, outlet := T(1), T(0)
				if i == 1 {
					sign = -1
					inlet = 0
					outlet = 1
				}
				for j := 1; j <= 8; j++ {
					p := at(T(j) / 8)
					require(t, p[0]+1e-3 >= p[1] && p[0] <= prev[0]+1e-3 && (p[1]-prev[1])*sign <= 1e-3, i, j, p)
					prev = p
				}
				require(t, abs(prev[0]-r.THotOut) <= 1e-3 && abs(at(inlet)[1]-20) <= 1e-3 && abs(at(outlet)[1]-r.TColdOut) <= 1e-3, i, r)
			}
		}
	}
}
