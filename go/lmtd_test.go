package hthx

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestLogMeanTemperatureDifferenceReplay(t *testing.T) {
	lmtdReplay[float64](t)
	lmtdReplay[float32](t)
}

func lmtdReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay2(t, "log_mean_temperature_difference", LogMeanTemperatureDifference[T])
	expectedErrors := 8
	if is32[T]() {
		expectedErrors = 9
	}
	require(t, r.Rows == 81 && r.ErrorRows == expectedErrors, r)
	for _, c := range []struct {
		name         string
		f            func(T, T, T, T) (T, error)
		rows, errors int
	}{
		{"counterflow_lmtd", CounterflowLmtd[T], 22, 14},
		{"parallel_flow_lmtd", ParallelFlowLmtd[T], 20, 13},
	} {
		r = replay(t, c.name, func(_ string, a []T) (T, error) { return c.f(a[0], a[1], a[2], a[3]) })
		require(t, r.Rows == c.rows && r.ErrorRows == c.errors, r)
	}
}

func TestLogMeanTemperatureDifferenceProperties(t *testing.T) {
	for _, pair := range [][2]float64{{1, 4}, {10, 10.5}, {1e-3, 1e3}, {7, 7}, {1, 1 + 1.0/1073741824}} {
		a, b := pair[0], pair[1]
		m := must(LogMeanTemperatureDifference(a, b))
		require(t, m == must(LogMeanTemperatureDifference(b, a)), pair, m)
		require(t, m >= math.Sqrt(a*b) && m <= (a+b)/2, pair, m)
		scaled := must(LogMeanTemperatureDifference(3*a, 3*b))
		require(t, near(scaled, 3*m, 4), pair, scaled, m)
	}
	require(t, must(LogMeanTemperatureDifference(7.0, 7.0)) == 7, "equal f64")
	require(t, must(LogMeanTemperatureDifference(float32(7), float32(7))) == 7, "equal f32")
}

func TestCounterflowLmtdAndParallelFlowLmtdInputOrder(t *testing.T) {
	for _, f := range []func(float64, float64, float64, float64) (float64, error){CounterflowLmtd[float64], ParallelFlowLmtd[float64]} {
		for i, name := range []string{"t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"} {
			a := [4]float64{}
			for j := i; j < 4; j++ {
				a[j] = math.NaN()
			}
			_, err := f(a[0], a[1], a[2], a[3])
			require(t, errorKey(err) == "InvalidInput:"+name, name, err)
		}
	}
	_, err := CounterflowLmtd(100.0, 30.0, 40.0, 105.0)
	require(t, errorKey(err) == "NoValue", err)
	_, err = LogMeanTemperatureDifference(0.0, math.NaN())
	require(t, errorKey(err) == "InvalidInput:dt_a", err)
}

func TestMeanTemperatureDifferenceEqualCapacityTemperatures(t *testing.T) {
	require(t, must(PAndR(20.0, 40.0, 100.0, 80.0)) == [2]float64{0.25, 1}, "P/R")
	require(t, must(MeanTemperatureDifference(Counterflow(), 100.0, 80.0, 20.0, 40.0)) == 60, "mean")
	require(t, must(UaFromTemperatures(Counterflow(), 100.0, 80.0, 20.0, 40.0, 120.0)) == 2, "UA")
}

func meanArrangement(code string) Arrangement {
	return lookup(map[string]Arrangement{"cf": Counterflow(), "pf": ParallelFlow(), "st0": ShellTube(0), "st1": ShellTube(1), "st2": ShellTube(2), "st4": ShellTube(4), "cu": CrossflowUnmixed(), "cmaxm": CrossflowCmaxMixed(), "cminm": CrossflowCminMixed(), "both": CrossflowBothMixed()}, code)
}

func TestMeanTemperatureDifferenceReplay(t *testing.T) {
	meanReplay[float64](t)
	meanReplay[float32](t)
}

func meanReplay[T Float](t *testing.T) {
	t.Helper()
	file := "../tests/data/mean_difference.tsv"
	if is32[T]() {
		file = "../tests/data/mean_difference_f32.tsv"
	}
	table := must(fixture.Read(file))
	good, bad := 0, 0
	for i, row := range table.Rows {
		a, b, c, d, q := T(num(row[2])), T(num(row[3])), T(num(row[4])), T(num(row[5])), T(num(row[6]))
		y, err := meanResult(row[0], meanArrangement(row[1]), a, b, c, d, q, int(num(row[7])))
		require(t, errorKey(err) == row[8], i, row, err)
		if err != nil {
			bad++
			continue
		}
		good++
		o, scale, k, x := num(row[9]), num(row[10]), num(row[11]), num(row[12])
		bound := k * eps[T]() * scale
		require(t, math.Abs(float64(y)-o) <= bound, i, row, y, bound)
		require(t, math.Abs(x-o) <= 1e-6*scale && math.Abs(float64(y)-x) <= bound+math.Abs(x-o), i, row, y)
	}
	require(t, good == 480 && bad == 29, file, good, bad)
	t.Logf("%s: rows=%d good=%d errors=%d", file, len(table.Rows), good, bad)
}

func meanResult[T Float](name string, a Arrangement, b, c, d, e, q T, component int) (T, error) {
	switch name {
	case "p_and_r":
		v, err := PAndR(b, c, d, e)
		return v[component], err
	case "mean_temperature_difference":
		return MeanTemperatureDifference(a, b, c, d, e)
	case "ua_from_temperatures":
		return UaFromTemperatures(a, b, c, d, e, q)
	default:
		panic("unknown mean fixture function: " + name)
	}
}

func TestPAndRAndUaFromTemperaturesEdges(t *testing.T) {
	temperatureRatioEdges[float64](t)
	temperatureRatioEdges[float32](t)
}

func temperatureRatioEdges[T Float](t *testing.T) {
	t.Helper()
	for _, pair := range [][4]T{{20, 40, 100, 80}, {100, 80, 20, 40}, {20, 40, 100, 100}} {
		pr := must(PAndR(pair[0], pair[1], pair[2], pair[3]))
		if pr[1] > 0 {
			other := must(PAndR(pair[2], pair[3], pair[0], pair[1]))
			require(t, abs(pr[0]*pr[1]-other[0]) <= 8*epsilon[T]() && abs(T(pr[1]*other[1])-T(1)) <= 8*epsilon[T](), pair, pr, other)
		}
	}
	for _, pair := range [][4]T{{20, 20, 100, 80}, {20, 40, 20, 0}, {20, 10, 100, 80}, {20, 120, 100, 80}, {20, 40, 100, 110}} {
		_, err := PAndR(pair[0], pair[1], pair[2], pair[3])
		require(t, errorKey(err) == "NoValue", pair, err)
	}
	for i, name := range []string{"t_in", "t_out", "t_other_in", "t_other_out"} {
		values := [4]T{20, 40, 100, 80}
		for j := i; j < 4; j++ {
			values[j] = T(math.NaN())
		}
		_, err := PAndR(values[0], values[1], values[2], values[3])
		require(t, errorKey(err) == "InvalidInput:"+name, name, err)
	}
	for _, a := range []Arrangement{Counterflow(), ParallelFlow(), ShellTube(2), CrossflowUnmixed(), CrossflowCmaxMixed(), CrossflowCminMixed()} {
		require(t, must(UaFromTemperatures(a, T(100), T(80), T(20), T(40), T(0))) == 0, a)
	}
	_, err := UaFromTemperatures(CrossflowBothMixed(), T(math.NaN()), T(80), T(20), T(40), T(-1))
	require(t, errorKey(err) == "InvalidInput:t_hot_in", err)
	_, err = UaFromTemperatures(CrossflowBothMixed(), T(100), T(80), T(20), T(40), T(-1))
	require(t, errorKey(err) == "InvalidInput:duty", err)
}
