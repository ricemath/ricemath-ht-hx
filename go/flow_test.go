package hthx

import (
	"errors"
	"math"
	"testing"
)

func TestCounterflowEffectivenessReplay(t *testing.T) {
	flowReplay[float64](t)
	flowReplay[float32](t)
}

func flowReplay[T Float](t *testing.T) {
	t.Helper()
	for name, f := range map[string]func(string, []T) (T, error){
		"counterflow_effectiveness":   func(_ string, a []T) (T, error) { return CounterflowEffectiveness(a[0], a[1]) },
		"parallel_flow_effectiveness": func(_ string, a []T) (T, error) { return ParallelFlowEffectiveness(a[0], a[1]) },
		"phase_change_effectiveness":  func(_ string, a []T) (T, error) { return PhaseChangeEffectiveness(a[0]) },
		"effectiveness":               func(v string, a []T) (T, error) { return Effectiveness(arrangement(v), a[0], a[1]) },
		"rate": func(v string, a []T) (T, error) {
			r, err := Rate(arrangement(v), a[0], a[1], a[2], a[3], a[4])
			return field(v, r), err
		},
	} {
		r := replay(t, name, f)
		require(t, r.Rows == lookup(map[string]int{"counterflow_effectiveness": 151, "parallel_flow_effectiveness": 151, "phase_change_effectiveness": 19, "effectiveness": 105, "rate": 236}, name), name, r)
	}
}

func TestCounterflowEffectivenessLargeNtuAndErrors(t *testing.T) {
	require(t, must(CounterflowEffectiveness(math.MaxFloat64, 0.5)) == 1, "large counterflow")
	require(t, must(CounterflowEffectiveness(float32(math.MaxFloat32), 1)) == 1, "large f32")
	require(t, near(must(ParallelFlowEffectiveness(math.MaxFloat64, 1)), 0.5, 2), "large parallel")
	_, err := CounterflowEffectiveness(math.NaN(), 2)
	var invalid *InvalidInputError
	require(t, errors.As(err, &invalid) && invalid.Name == "ntu", err)
}
