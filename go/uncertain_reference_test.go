package hthx

import (
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

const referenceTable = "../tests/data/uncertain_reference.tsv"

const referenceCopy = "testdata/uncertain_reference.tsv"

const referenceTol = 1e-9

// referenceGradients maps a table function to its Go Propagate form. A table
// function that is not here has no Go form yet; the test reports it by name.
var referenceGradients = map[string]func(v []float64) (Result[float64], error){
	"parallel_flow_effectiveness": func(v []float64) (Result[float64], error) {
		return ParallelFlowEffectivenessPropagate(v, make([]float64, 2), nil)
	},
	"counterflow_effectiveness": func(v []float64) (Result[float64], error) {
		return CounterflowEffectivenessPropagate(v, make([]float64, 2), nil)
	},
	"log_mean_temperature_difference": func(v []float64) (Result[float64], error) {
		return LogMeanTemperatureDifferencePropagate(v, make([]float64, 2), nil)
	},
	"counterflow_ntu": func(v []float64) (Result[float64], error) {
		return CounterflowNtuPropagate(v, make([]float64, 2), nil)
	},
	"parallel_flow_ntu": func(v []float64) (Result[float64], error) {
		return ParallelFlowNtuPropagate(v, make([]float64, 2), nil)
	},
	"phase_change_ntu": func(v []float64) (Result[float64], error) {
		return PhaseChangeNtuPropagate(v, make([]float64, 1), nil)
	},
	"counterflow_temperatures_at:hot":    profileRef(CounterflowTemperaturesAtPropagate[float64], 0),
	"counterflow_temperatures_at:cold":   profileRef(CounterflowTemperaturesAtPropagate[float64], 1),
	"parallel_flow_temperatures_at:hot":  profileRef(ParallelFlowTemperaturesAtPropagate[float64], 0),
	"parallel_flow_temperatures_at:cold": profileRef(ParallelFlowTemperaturesAtPropagate[float64], 1),
	"crossflow_unmixed_effectiveness": func(v []float64) (Result[float64], error) {
		return CrossflowUnmixedEffectivenessPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_unmixed_ntu": func(v []float64) (Result[float64], error) {
		return CrossflowUnmixedNtuPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_cmax_mixed_effectiveness": func(v []float64) (Result[float64], error) {
		return CrossflowCmaxMixedEffectivenessPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_cmin_mixed_effectiveness": func(v []float64) (Result[float64], error) {
		return CrossflowCminMixedEffectivenessPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_both_mixed_effectiveness": func(v []float64) (Result[float64], error) {
		return CrossflowBothMixedEffectivenessPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_cmax_mixed_ntu": func(v []float64) (Result[float64], error) {
		return CrossflowCmaxMixedNtuPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_cmin_mixed_ntu": func(v []float64) (Result[float64], error) {
		return CrossflowCminMixedNtuPropagate(v, make([]float64, 2), nil)
	},
	"crossflow_both_mixed_ntu": func(v []float64) (Result[float64], error) {
		return CrossflowBothMixedNtuPropagate(v, make([]float64, 2), nil)
	},
	"phase_change_effectiveness": func(v []float64) (Result[float64], error) {
		return PhaseChangeEffectivenessPropagate(v, make([]float64, 1), nil)
	},
}

func profileRef(f func(v, s []float64, c [][]float64) ([2]Result[float64], error), k int) func([]float64) (Result[float64], error) {
	return func(v []float64) (Result[float64], error) {
		r, err := f(v, make([]float64, 6), nil)
		return r[k], err
	}
}

func parseFloats(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, f := range parts {
		x, err := strconv.ParseFloat(f, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, x)
	}
	return out
}

func TestUncertainReference(t *testing.T) {
	data, err := os.ReadFile(referenceTable)
	if err != nil { // the module alone: use the copy
		data, err = os.ReadFile(referenceCopy)
	}
	if err != nil {
		t.Fatal(err)
	}
	missing := map[string]int{}
	var order []string
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" {
			continue
		}
		f := strings.Split(line, "\t")
		var name string
		var x, w []float64
		if strings.HasPrefix(f[0], "p3:") {
			name = strings.Split(f[0], ":")[1]
			if strings.HasSuffix(name, "_temperatures_at") {
				name += ":" + strings.Split(f[0], ":")[3]
			}
			x = parseFloats(t, f[1])
			w = parseFloats(t, f[2])
			if len(w) > len(x) { // the first number is the value, the rest the gradient
				w = w[len(w)-len(x):]
			}
		} else {
			name = f[0]
			var cells []string
			for _, c := range f[1:] {
				if c != "" {
					cells = append(cells, c)
				}
			}
			n := len(cells) / 2
			x = parseFloats(t, strings.Join(cells[:n], ","))
			w = parseFloats(t, strings.Join(cells[n:], ","))
		}
		fn, ok := referenceGradients[name]
		if !ok {
			if shellReplayed[name] { // replayed by TestShellReference
				continue
			}
			if missing[name] == 0 {
				order = append(order, name)
			}
			missing[name]++
			continue
		}
		res, err := fn(x)
		if err != nil {
			t.Fatalf("%s %v: %v", name, x, err)
		}
		for i := range x {
			want := w[len(w)-len(x)+i]
			if math.Abs(res.Gradient[i]-want) > referenceTol*math.Max(math.Abs(want), 1e-12) {
				t.Errorf("%s %v: gradient %d got %v want %v", name, x, i, res.Gradient[i], want)
			}
		}
		rows++
	}
	if rows < 7 {
		t.Fatalf("only %d rows replayed", rows)
	}
	for _, name := range order {
		t.Run("missing/"+name, func(t *testing.T) {
			t.Skipf("%s: no Go U form yet (%d table rows not replayed)", name, missing[name])
		})
	}
}

// TestReferenceCopyEqual: the module must work alone, so go/testdata holds a
// copy. In the repository the copy and the original must have equal bytes.
func TestReferenceCopyEqual(t *testing.T) {
	copyData, err := os.ReadFile(referenceCopy)
	if err != nil {
		t.Fatal(err)
	}
	orig, err := os.ReadFile(referenceTable)
	if err != nil {
		t.Skip("module alone: no original table to compare")
	}
	if string(copyData) != string(orig) {
		t.Fatal("copy differs from tests/data/uncertain_reference.tsv")
	}
}
