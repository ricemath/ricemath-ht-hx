package hthx

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestShellTubeEffectivenessReplay(t *testing.T) {
	shellReplay[float64](t, 392, 59)
	shellReplay[float32](t, 353, 63)
}

func shellReplay[T Float](t *testing.T, inverseRows, inverseErrors int) {
	t.Helper()
	for _, c := range []struct {
		name         string
		f            func(T, T, uint32) (T, error)
		rows, errors int
	}{
		{"shell_tube_effectiveness", ShellTubeEffectiveness[T], 440, 8},
		{"shell_tube_ntu", ShellTubeNtu[T], inverseRows, inverseErrors},
	} {
		r := replay(t, c.name, func(v string, a []T) (T, error) { return c.f(a[0], a[1], passes(v)) })
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors, c.name, r)
	}
}

func seriesFunctions[T Float]() map[string]func(T, T, uint32) (T, error) {
	return map[string]func(T, T, uint32) (T, error){
		"series_counterflow_effectiveness":      SeriesCounterflowEffectiveness[T],
		"series_counterflow_unit_effectiveness": SeriesCounterflowUnitEffectiveness[T],
		"series_parallel_effectiveness":         SeriesParallelEffectiveness[T],
		"series_parallel_unit_effectiveness":    SeriesParallelUnitEffectiveness[T],
	}
}

func TestSeriesCounterflowEffectivenessRowsAndRouteP(t *testing.T) {
	seriesReplay[float64](t, "../tests/data/series_units.tsv")
	seriesReplay[float32](t, "../tests/data/series_units_f32.tsv")
	seriesIdentities[float64](t)
	seriesIdentities[float32](t)
}

func seriesReplay[T Float](t *testing.T, file string) {
	t.Helper()
	table := must(fixture.Read(file))
	for name, f := range seriesFunctions[T]() {
		r := replayReport{}
		for _, row := range table.Rows {
			get := func(c string) string { return row[table.Col(c)] }
			if get("function") != name {
				continue
			}
			r.Rows++
			y, err := f(T(num(get("a1"))), T(num(get("a2"))), passes(get("a3")))
			require(t, errorKey(err) == get("error"), name, row, err)
			if err != nil {
				r.ErrorRows++
				continue
			}
			o, scale, k, x := num(get("o")), num(get("scale")), num(get("k")), num(get("x"))
			bound := k * eps[T]() * scale
			require(t, math.Abs(float64(y)-o) <= bound, name, row, y)
			require(t, math.Abs(float64(y)-x) <= bound+math.Abs(x-o), name, row, y)
			r.XRows++
			r.Worst = math.Max(r.Worst, math.Abs(float64(y)-o)/(eps[T]()*scale))
		}
		require(t, r.Rows == 197, name, r)
		t.Logf("%s %s: %+v", file, name, r)
	}
}

func seriesIdentities[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []uint32{1, 2, 3, 4, 8, 32} {
		for _, cr := range []T{0, 0.5, 1 - 0x1p-20, 1} {
			for _, ntu := range []T{1e-6, 0.1, 1, 3} {
				shell := must(ShellTubeEffectiveness(ntu, cr, 1))
				require(t, near(must(SeriesCounterflowEffectiveness(shell, cr, n)), must(ShellTubeEffectiveness(T(n)*ntu, cr, n)), 256), n, cr, ntu)
				for _, c := range []struct {
					forward, inverse func(T, T, uint32) (T, error)
					flow             func(T, T) (T, error)
				}{
					{SeriesCounterflowEffectiveness[T], SeriesCounterflowUnitEffectiveness[T], CounterflowEffectiveness[T]},
					{SeriesParallelEffectiveness[T], SeriesParallelUnitEffectiveness[T], ParallelFlowEffectiveness[T]},
				} {
					unit, total := must(c.flow(ntu/T(n), cr)), must(c.flow(ntu, cr))
					combined := must(c.forward(unit, cr, n))
					require(t, near(combined, total, 256), n, cr, ntu, combined, total)
					require(t, near(must(c.inverse(combined, cr, n)), unit, 256), n, cr, ntu)
				}
			}
		}
	}
	seriesEndpoints[T](t)
}

func seriesEndpoints[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		f        func(T, T, uint32) (T, error)
		parallel bool
	}{
		{SeriesCounterflowEffectiveness[T], false},
		{SeriesCounterflowUnitEffectiveness[T], false},
		{SeriesParallelEffectiveness[T], true},
		{SeriesParallelUnitEffectiveness[T], true},
	} {
		require(t, must(c.f(0, 1, math.MaxUint32)) == 0, "zero endpoint")
		if !c.parallel {
			require(t, must(c.f(1, 1, math.MaxUint32)) == 1, "one endpoint")
			continue
		}
		for _, cr := range []T{0, 0.5, 1} {
			_, err := c.f(1/(1+cr), cr, 1)
			var noValue *NoValueError
			require(t, errors.As(err, &noValue), cr, err)
		}
	}
}

func TestShellTubeEffectivenessZeroCrMatchesPhaseChange(t *testing.T) {
	for _, n := range []uint32{1, 2, 4} {
		for _, ntu := range []float64{0, 1e-8, 0.3, 1.5, 6, 100} {
			require(t, must(ShellTubeEffectiveness(ntu, 0, n)) == must(PhaseChangeEffectiveness(ntu)), n, ntu)
		}
	}
}

func TestShellTubeEffectivenessFlowBoundsAndMoreShells(t *testing.T) {
	for _, cr := range []float64{0.25, 0.75, 1} {
		for _, ntu := range []float64{0.3, 1.5, 6} {
			one, four := must(ShellTubeEffectiveness(ntu, cr, 1)), must(ShellTubeEffectiveness(ntu, cr, 4))
			parallel, counter := must(ParallelFlowEffectiveness(ntu, cr)), must(CounterflowEffectiveness(ntu, cr))
			require(t, parallel <= one && one <= four && four <= counter, cr, ntu)
		}
	}
}

func TestShellTubeNtuInverseRoundTrip(t *testing.T) {
	for _, n := range []uint32{1, 2, 4} {
		for _, cr := range []float64{0, 0.5, 1 - 1e-7, 1} {
			for _, ntu := range []float64{0.01, 0.8, 3} {
				v := must(ShellTubeEffectiveness(ntu, cr, n))
				back := must(ShellTubeNtu(v, cr, n))
				require(t, math.Abs(back-ntu) <= 1e-9*ntu, n, cr, ntu, back)
			}
		}
	}
}

func TestShellTubeEffectivenessChecksFollowArgumentOrderBeforeLimits(t *testing.T) {
	for _, c := range []struct {
		f     func(float64, float64, uint32) (float64, error)
		first string
	}{
		{ShellTubeEffectiveness[float64], "ntu"}, {ShellTubeNtu[float64], "effectiveness"},
	} {
		for _, row := range []struct {
			a, cr float64
			n     uint32
			name  string
		}{
			{-1, 2, 0, c.first},
			{math.NaN(), 2, 0, c.first},
			{math.Inf(1), 2, 0, c.first},
			{0, 2, 0, "cr"},
			{1, math.NaN(), 0, "cr"},
			{1, math.Inf(1), 0, "cr"},
			{1, 0.5, 0, "shell_passes"},
			{0, 0.5, 0, "shell_passes"},
		} {
			_, err := c.f(row.a, row.cr, row.n)
			var invalid *InvalidInputError
			require(t, errors.As(err, &invalid) && invalid.Name == row.name, row, err)
		}
	}
	for _, row := range [][2]float64{{0.99, 1}, {1, 0}} {
		_, err := ShellTubeNtu(row[0], row[1], 1)
		var noValue *NoValueError
		require(t, errors.As(err, &noValue), row, err)
	}
}

func TestShellTubeEffectivenessManyShellsAllowOverflowInCombination(t *testing.T) {
	require(t, must(ShellTubeEffectiveness(1e6, 0.01, 1000)) == 1, "float64 overflow")
	require(t, must(ShellTubeEffectiveness(float32(1e6), 0.01, 1000)) == 1, "float32 overflow")
}
