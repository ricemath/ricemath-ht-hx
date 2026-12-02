package hthx

import (
	"io/fs"
	"math"
	"os"
	"regexp"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-ht-hx-rust/go/internal/fixture"
)

func TestNtuSizeUaAndCounterflowTemperaturesAtReplay(t *testing.T) {
	dataReplay[float64](t, "")
	dataReplay[float32](t, "_f32")
}

func dataReplay[T Float](t *testing.T, suffix string) {
	t.Helper()
	for _, data := range []string{"flow_profiles", "sizing"} {
		file := "../tests/data/" + data + suffix + ".tsv"
		table := must(fixture.Read(file))
		report := replayReport{}
		for _, row := range table.Rows {
			get := func(c string) string { return row[table.Col(c)] }
			a := args[T](table, row)
			var y []T
			var err error
			columns := [][2]string{{"o", "x"}}
			if data == "flow_profiles" {
				f := lookup(map[string]func(T, T, T, T, T, T) ([2]T, error){"counterflow_temperatures_at": CounterflowTemperaturesAt[T], "parallel_flow_temperatures_at": ParallelFlowTemperaturesAt[T]}, get("function"))
				var pair [2]T
				pair, err = f(a[0], a[1], a[2], a[3], a[4], T(num(get("a6"))))
				y, columns = pair[:], [][2]string{{"o_h", "x_h"}, {"o_c", "x_c"}}
			} else {
				arr := lookup(map[string]Arrangement{"cf": Counterflow(), "pf": ParallelFlow(), "st1": ShellTube(1), "st2": ShellTube(2), "cu": CrossflowUnmixed(), "cmaxm": CrossflowCmaxMixed(), "cminm": CrossflowCminMixed(), "both": CrossflowBothMixed()}, get("arrangement"))
				var v T
				if get("function") == "ntu" {
					v, err = Ntu(arr, a[0], a[1])
				} else {
					require(t, get("function") == "size_ua", row)
					v, err = SizeUa(arr, a[0], a[1], a[2], a[3], a[4])
				}
				y = []T{v}
			}
			report.Rows++
			require(t, errorKey(err) == get("error"), row, err)
			if err != nil {
				report.ErrorRows++
				continue
			}
			for i, c := range columns {
				o, x, bound := num(get(c[0])), num(get(c[1])), num(get("k"))*eps[T]()*num(get("scale"))
				require(t, math.Abs(float64(y[i])-o) <= bound && math.Abs(float64(y[i])-x) <= bound+math.Abs(x-o), row, y)
				report.XRows++
			}
		}
		require(t, report.Rows == lookup(map[string]int{"flow_profiles": 146, "sizing": 95}, data) && report.ErrorRows == lookup(map[string]int{"flow_profiles": 18, "sizing": 11}, data), report)
		t.Logf("%s: %+v", file, report)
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

func TestRateInputChecksAndOverflow(t *testing.T) {
	for i, name := range []string{"t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"} {
		a := [5]float64{100, 20, 1, 1, 1}
		for j := i; j < len(a); j++ {
			a[j] = math.NaN()
		}
		_, err := Rate(ShellTube(0), a[0], a[1], a[2], a[3], a[4])
		require(t, errorKey(err) == "InvalidInput:"+name, name, err)
	}
	for _, a := range [][5]float64{{math.MaxFloat64, -math.MaxFloat64, 1, 1, 1}, {math.MaxFloat64, 0, 4, 4, 4}} {
		_, err := Rate(Counterflow(), a[0], a[1], a[2], a[3], a[4])
		require(t, errorKey(err) == "NoValue", a, err)
	}
}
