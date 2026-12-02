package hthx

import (
	"errors"
	"math"
	"testing"
)

func TestCounterflowNtuParallelFlowNtuPhaseChangeNtuCrossflowUnmixedEffectivenessCrossflowUnmixedNtuReplay(t *testing.T) {
	flowInverseReplay[float64](t)
	flowInverseReplay[float32](t)
}

func flowInverseReplay[T Float](t *testing.T) {
	t.Helper()
	counts := [][2]int{{131, 17}, {128, 26}, {17, 5}, {152, 8}, {61, 14}}
	if is32[T]() {
		counts = [][2]int{{123, 17}, {115, 29}, {15, 5}, {152, 8}, {59, 14}}
	}
	fs := []func(T, T) (T, error){CounterflowNtu[T], ParallelFlowNtu[T], func(e, _ T) (T, error) { return PhaseChangeNtu(e) }, CrossflowUnmixedEffectiveness[T], CrossflowUnmixedNtu[T]}
	for i, name := range []string{"counterflow_ntu", "parallel_flow_ntu", "phase_change_ntu", "crossflow_unmixed_effectiveness", "crossflow_unmixed_ntu"} {
		r := replay(t, name, func(_ string, a []T) (T, error) {
			cr := T(0)
			if len(a) > 1 {
				cr = a[1]
			}
			return fs[i](a[0], cr)
		})
		require(t, r.Rows == counts[i][0] && r.ErrorRows == counts[i][1], name, r)
	}
}

func TestCounterflowNtuParallelFlowNtuLimitsAndContinuity(t *testing.T) {
	require(t, must(CounterflowNtu(0.5, 1.0)) == 1, "equal capacities")
	require(t, must(CounterflowNtu(0.0, 0.7)) == 0, "zero")
	_, err := CounterflowNtu(1.0, 0.5)
	require(t, errorKey(err) == "NoValue", err)
	_, err = ParallelFlowNtu(0.5, 1.0)
	require(t, errorKey(err) == "NoValue", err)
	atOne := must(CounterflowNtu(0.6, 1.0))
	nearOne := must(CounterflowNtu(0.6, 1.0-1e-12))
	require(t, math.Abs(nearOne-atOne) < 1e-9*atOne, nearOne, atOne)
}

func TestCounterflowNtuParallelFlowNtuPhaseChangeNtuInputChecks(t *testing.T) {
	for _, f := range []func(float64, float64) (float64, error){CounterflowNtu[float64], ParallelFlowNtu[float64], CrossflowUnmixedNtu[float64]} {
		binaryInputChecks(t, f, "effectiveness")
	}
	for _, e := range []float64{math.NaN(), math.Inf(1), -1, 2} {
		_, err := PhaseChangeNtu(e)
		require(t, errorKey(err) == "InvalidInput:effectiveness", e, err)
	}
}

func TestCounterflowNtuParallelFlowNtuPhaseChangeNtuZeroAndPhaseChangeLimits(t *testing.T) {
	for _, cr := range []float32{0, 0.7, 1} {
		require(t, must(CounterflowNtu(float32(0), cr)) == 0, cr)
		require(t, must(ParallelFlowNtu(float32(0), cr)) == 0, cr)
	}
	require(t, must(PhaseChangeNtu(float32(0))) == 0, "zero phase change")
	_, err := PhaseChangeNtu(float32(1))
	require(t, errorKey(err) == "NoValue", err)
	for _, e := range []float64{1e-8, 0.3, 0.9} {
		phase := must(PhaseChangeNtu(e))
		require(t, must(ParallelFlowNtu(e, 0)) == phase, e)
		require(t, near(must(CounterflowNtu(e, 0)), phase, 4), e)
	}
}

func binaryInputChecks(t *testing.T, f func(float64, float64) (float64, error), first string) {
	t.Helper()
	for _, a := range [][2]float64{{math.NaN(), math.NaN()}, {math.Inf(1), 0}, {-1, 2}} {
		_, err := f(a[0], a[1])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == first, a, err)
	}
	for _, a := range [][2]float64{{0, math.NaN()}, {1, math.NaN()}, {0, -1}, {1, 1.1}, {0, math.Inf(1)}} {
		_, err := f(a[0], a[1])
		var invalid *InvalidInputError
		require(t, errors.As(err, &invalid) && invalid.Name == "cr", a, err)
	}
}
