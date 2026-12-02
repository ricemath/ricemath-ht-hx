package hthx

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestEffectivenessAndRateReplay(t *testing.T) {
	ratingReplay[float64](t)
	ratingReplay[float32](t)
}

func ratingReplay[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "effectiveness", func(v string, a []T) (T, error) { return Effectiveness(arrangement(v), a[0], a[1]) })
	require(t, r.Rows == 105 && r.ErrorRows == 9, r)
	r = replay(t, "rate", func(v string, a []T) (T, error) {
		r, err := Rate(arrangement(v), a[0], a[1], a[2], a[3], a[4])
		if err != nil {
			return 0, err
		}
		return field(v, r), nil
	})
	require(t, r.Rows == 236 && r.ErrorRows == 20, r)
}

func TestRateEnergyBalanceOutletBoundsAndLimits(t *testing.T) {
	ratingProperties[float64](t, 1e-12)
	ratingProperties[float32](t, 1e-5)
}

func ratingProperties[T Float](t *testing.T, tolerance float64) {
	t.Helper()
	relative := func(a, b T) { t.Helper(); require(t, math.Abs(float64(a-b)) <= tolerance*math.Abs(float64(b)), a, b) }
	for _, arr := range []Arrangement{Counterflow(), ParallelFlow(), ShellTube(1), ShellTube(2), CrossflowUnmixed(), CrossflowCmaxMixed(), CrossflowCminMixed(), CrossflowBothMixed()} {
		for _, a := range [][5]T{{100, 20, 2, 1, 1.5}, {100, 20, 1, 3, 4}} {
			h, c, ch, cc, ua := a[0], a[1], a[2], a[3], a[4]
			r := must(Rate(arr, h, c, ch, cc, ua))
			relative(ch*(h-r.THotOut), r.Duty)
			relative(cc*(r.TColdOut-c), r.Duty)
			require(t, r.THotOut >= c && r.THotOut <= h && r.TColdOut >= c && r.TColdOut <= h, arr, r)
			require(t, must(Rate(arr, h, c, ch, cc, 0)) == (Rating[T]{Duty: 0, THotOut: h, TColdOut: c}), arr)
			require(t, must(Rate(arr, h, h, ch, cc, ua)) == (Rating[T]{Duty: 0, THotOut: h, TColdOut: h}), arr)
			s := must(Rate(arr, h, c, cc, ch, ua))
			relative(s.Duty, r.Duty)
			relative(h-s.THotOut, r.TColdOut-c)
			relative(s.TColdOut-c, h-r.THotOut)
			if arr == Counterflow() {
				cmin := fmin(ch, cc)
				relative(r.Duty, must(CounterflowEffectiveness(ua/cmin, cmin/fmax(ch, cc)))*cmin*(h-c))
			}
		}
	}
}

func TestRateInputChecksFollowArgumentOrder(t *testing.T) {
	for _, c := range []struct {
		a    [5]float64
		name string
	}{
		{[5]float64{math.NaN(), math.NaN(), 0, 0, -1}, "t_hot_in"},
		{[5]float64{100, math.Inf(1), 0, 0, -1}, "t_cold_in"},
		{[5]float64{100, 101, 0, 0, -1}, "t_cold_in"},
		{[5]float64{100, 20, 0, 0, -1}, "c_hot"},
		{[5]float64{100, 20, 1, 0, -1}, "c_cold"},
		{[5]float64{100, 20, 1, 1, -1}, "ua"},
		{[5]float64{100, 20, 1, 1, 1}, "shell_passes"},
	} {
		a := c.a
		_, err := Rate(ShellTube(0), a[0], a[1], a[2], a[3], a[4])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == c.name, c, err)
	}
}

func TestRateDerivedNtuAndResultOverflowAreReported(t *testing.T) {
	for _, c := range []struct {
		arr Arrangement
		a   [5]float64
		key string
	}{
		{Counterflow(), [5]float64{100, 20, 0x1p-1022, 1, math.MaxFloat64}, "InvalidInput:ntu"},
		{Counterflow(), [5]float64{math.MaxFloat64, -math.MaxFloat64, 1, 1, 1}, "NoValue"},
		{Counterflow(), [5]float64{math.MaxFloat64, 0, 4, 4, 4}, "NoValue"},
		{CrossflowUnmixed(), [5]float64{100, 20, 1, 1, 1e6 + 1}, "InvalidInput:ntu"},
	} {
		a := c.a
		_, err := Rate(c.arr, a[0], a[1], a[2], a[3], a[4])
		require(t, errorKey(err) == c.key, c, err)
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"shell_tube_correction_factor":           ShellTubeCorrectionFactor[float64],
		"shell_tube_max_p":                       ShellTubeMaxP[float64],
		"correction_factor":                      CorrectionFactor[float64],
		"crossflow_unmixed_ntu":                  CrossflowUnmixedNtu[float64],
		"crossflow_cmax_mixed_effectiveness":     CrossflowCmaxMixedEffectiveness[float64],
		"crossflow_cmin_mixed_effectiveness":     CrossflowCminMixedEffectiveness[float64],
		"crossflow_both_mixed_effectiveness":     CrossflowBothMixedEffectiveness[float64],
		"crossflow_cmax_mixed_ntu":               CrossflowCmaxMixedNtu[float64],
		"crossflow_cmin_mixed_ntu":               CrossflowCminMixedNtu[float64],
		"crossflow_both_mixed_peak":              CrossflowBothMixedPeak[float64],
		"crossflow_both_mixed_ntu":               CrossflowBothMixedNtu[float64],
		"crossflow_unmixed_effectiveness":        CrossflowUnmixedEffectiveness[float64],
		"crossflow_unmixed_effectiveness_approx": CrossflowUnmixedEffectivenessApprox[float64],
		"counterflow_effectiveness":              CounterflowEffectiveness[float64],
		"parallel_flow_effectiveness":            ParallelFlowEffectiveness[float64],
		"phase_change_effectiveness":             PhaseChangeEffectiveness[float64],
		"counterflow_temperatures_at":            CounterflowTemperaturesAt[float64],
		"parallel_flow_temperatures_at":          ParallelFlowTemperaturesAt[float64],
		"counterflow_ntu":                        CounterflowNtu[float64],
		"parallel_flow_ntu":                      ParallelFlowNtu[float64],
		"phase_change_ntu":                       PhaseChangeNtu[float64],
		"log_mean_temperature_difference":        LogMeanTemperatureDifference[float64],
		"counterflow_lmtd":                       CounterflowLmtd[float64],
		"parallel_flow_lmtd":                     ParallelFlowLmtd[float64],
		"p_and_r":                                PAndR[float64],
		"mean_temperature_difference":            MeanTemperatureDifference[float64],
		"ua_from_temperatures":                   UaFromTemperatures[float64],
		"effectiveness":                          Effectiveness[float64],
		"rate":                                   Rate[float64],
		"ntu":                                    Ntu[float64],
		"size_ua":                                SizeUa[float64],
		"shell_tube_effectiveness":               ShellTubeEffectiveness[float64],
		"shell_tube_ntu":                         ShellTubeNtu[float64],
		"series_counterflow_effectiveness":       SeriesCounterflowEffectiveness[float64],
		"series_counterflow_unit_effectiveness":  SeriesCounterflowUnitEffectiveness[float64],
		"series_parallel_effectiveness":          SeriesParallelEffectiveness[float64],
		"series_parallel_unit_effectiveness":     SeriesParallelUnitEffectiveness[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z0-9_]+)`)
	for _, module := range []string{"correction", "crossflow_inverse", "crossflow_mixed", "crossflow_unmixed", "flow", "flow_inverse", "lmtd", "rating", "shell_tube"} {
		source := string(must(fs.ReadFile(os.DirFS("../src"), module+".rs")))
		source, _, _ = strings.Cut(source, "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(source, -1) {
			names[match[1]] = true
		}
	}
	require(t, len(names) == 37 && len(ports) == 37, len(names), len(ports))
	for name := range names {
		require(t, ports[name] != nil, "missing Go port: ", name)
	}
	for name := range ports {
		require(t, names[name], "unknown Rust function: ", name)
	}
}

func TestNtuAndSizeUaReplay(t *testing.T) {
	sizingReplay[float64](t, "../tests/data/sizing.tsv")
	sizingReplay[float32](t, "../tests/data/sizing_f32.tsv")
}

func sizingReplay[T Float](t *testing.T, file string) {
	t.Helper()
	table := must(fixture.Read(file))
	report := replayReport{}
	for _, row := range table.Rows {
		get := func(c string) string { return row[table.Col(c)] }
		arr := lookup(map[string]Arrangement{"cf": Counterflow(), "pf": ParallelFlow(), "st1": ShellTube(1), "st2": ShellTube(2), "cu": CrossflowUnmixed(), "cmaxm": CrossflowCmaxMixed(), "cminm": CrossflowCminMixed(), "both": CrossflowBothMixed()}, get("arrangement"))
		a := args[T](table, row)
		var y T
		var err error
		switch get("function") {
		case "ntu":
			y, err = Ntu(arr, a[0], a[1])
		case "size_ua":
			y, err = SizeUa(arr, a[0], a[1], a[2], a[3], a[4])
		default:
			t.Fatal("unknown sizing function", row)
		}
		report.Rows++
		require(t, errorKey(err) == get("error"), row, err)
		if err != nil {
			report.ErrorRows++
			continue
		}
		o, x, scale := num(get("o")), num(get("x")), num(get("scale"))
		bound := num(get("k")) * eps[T]() * scale
		require(t, math.Abs(float64(y)-o) <= bound && math.Abs(float64(y)-x) <= bound+math.Abs(x-o), row, y)
		report.XRows++
	}
	require(t, report.Rows == 95 && report.ErrorRows == 11, report)
	t.Logf("%s: %+v", file, report)
}

func TestNtuDispatchAndSizeUaChecks(t *testing.T) {
	for _, arr := range []Arrangement{Counterflow(), ParallelFlow(), ShellTube(1), ShellTube(2), CrossflowUnmixed(), CrossflowCmaxMixed(), CrossflowCminMixed()} {
		for _, c := range []float64{0, 0.5, 1} {
			for _, n := range []float64{0, 0.1, 1, 3} {
				e := must(Effectiveness(arr, n, c))
				require(t, math.Abs(must(Ntu(arr, e, c))-n) <= 1e-10*math.Max(n, 1), arr, n, c)
			}
		}
	}
	for _, c := range []struct {
		arr Arrangement
		a   [5]float64
		key string
	}{
		{Counterflow(), [5]float64{math.NaN(), math.NaN(), 0, 0, -1}, "InvalidInput:t_hot_in"},
		{Counterflow(), [5]float64{100, math.Inf(1), 0, 0, -1}, "InvalidInput:t_cold_in"},
		{Counterflow(), [5]float64{100, 101, 0, 0, -1}, "InvalidInput:t_cold_in"},
		{Counterflow(), [5]float64{100, 20, 0, 0, -1}, "InvalidInput:c_hot"},
		{Counterflow(), [5]float64{100, 20, 1, 0, -1}, "InvalidInput:c_cold"},
		{Counterflow(), [5]float64{100, 20, 1, 1, -1}, "InvalidInput:duty"},
		{Counterflow(), [5]float64{20, 20, 1, 1, 1}, "NoValue"},
		{CrossflowBothMixed(), [5]float64{100, 20, 1, 1, 1}, "InvalidInput:arrangement"},
		{ShellTube(0), [5]float64{100, 20, 1, 1, 0}, "InvalidInput:shell_passes"},
	} {
		a := c.a
		_, err := SizeUa(c.arr, a[0], a[1], a[2], a[3], a[4])
		require(t, errorKey(err) == c.key, c, err)
	}
	require(t, must(SizeUa(CrossflowBothMixed(), 20.0, 20, 1, 1, 0)) == 0, "equal inlets short circuit")
	_, err := Ntu(CrossflowBothMixed(), math.NaN(), math.NaN())
	require(t, errorKey(err) == "InvalidInput:arrangement", err)
	unknown := Arrangement{Kind: 255}
	_, err = Effectiveness(unknown, 1.0, 0.5)
	require(t, errorKey(err) == "InvalidInput:arrangement", err)
	_, err = Ntu(unknown, 0.5, 0.5)
	require(t, errorKey(err) == "InvalidInput:arrangement", err)
}
