package hthx

import (
	"math"
	"testing"
)

func TestCrossflowUnmixedNtuReplay(t *testing.T) {
	unmixedInverseReplay[float64](t)
	unmixedInverseReplay[float32](t)
}

func unmixedInverseReplay[T Float](t *testing.T) {
	t.Helper()
	count := 61
	if is32[T]() {
		count = 59
	}
	r := replay2(t, "crossflow_unmixed_ntu", CrossflowUnmixedNtu[T])
	require(t, r.Rows == count && r.ErrorRows == 14, r)
}

func TestCrossflowUnmixedNtuForwardInverseRoundTrips(t *testing.T) {
	for _, cr := range []float64{0, 0.3, 1} {
		for _, n := range []float64{1e-6, 0.5, 4, 20} {
			e := must(CrossflowUnmixedEffectiveness(n, cr))
			result := must(CrossflowUnmixedNtu(e, cr))
			require(t, math.Abs(result-n) <= 1e-8*n, n, cr, result)
		}
	}
}

func TestCrossflowUnmixedNtuZeroUnattainableAndIncreasing(t *testing.T) {
	unmixedInverseLimits[float64](t)
	unmixedInverseLimits[float32](t)
}

func unmixedInverseLimits[T Float](t *testing.T) {
	t.Helper()
	require(t, must(CrossflowUnmixedNtu(T(0), T(0.5))) == 0, "zero")
	for _, cr := range []T{0, 0.5, 1} {
		_, err := CrossflowUnmixedNtu(T(1), cr)
		require(t, errorKey(err) == "NoValue", cr, err)
	}
	previous := T(0)
	for _, e := range []T{0.1, 0.4, 0.7, 0.9} {
		n := must(CrossflowUnmixedNtu(e, T(0.5)))
		result := must(CrossflowUnmixedEffectiveness(n, T(0.5)))
		require(t, n > previous && abs(result-e) <= 16*epsilon[T]()*e, n, result, e)
		previous = n
	}
	largest := must(CrossflowUnmixedEffectiveness(T(1e6), T(1)))
	_, err := CrossflowUnmixedNtu(largest, T(1))
	require(t, errorKey(err) == "NoValue", largest, err)
}

func TestCrossflowUnmixedNtuInputChecksPrecedeSpecialCases(t *testing.T) {
	for _, c := range []struct {
		e, cr float64
		name  string
	}{
		{math.NaN(), math.NaN(), "effectiveness"},
		{0, math.NaN(), "cr"},
		{1, math.NaN(), "cr"},
		{-0.1, 2, "effectiveness"},
		{1.1, 0, "effectiveness"},
		{0, -1, "cr"},
	} {
		_, err := CrossflowUnmixedNtu(c.e, c.cr)
		require(t, errorKey(err) == "InvalidInput:"+c.name, c, err)
	}
}
