package hthx

import (
	"errors"
	"testing"
)

func TestSolveRisingAndFalling(t *testing.T) {
	x, e := solveMonotone(func(x float64) (float64, error) { return float64(x*x) + x, nil }, 0, 10, growNo, 6)
	require(t, !(e != nil || !near(x, 2, 4)), x, e)
	x, e = solveMonotone(func(x float64) (float64, error) { return 1 / x, nil }, 0.25, 4, growNo, 3)
	require(t, !(e != nil || !near(x, 1.0/3, 4)), x, e)
	y, e := solveMonotone(func(x float32) (float32, error) { return float32(x*x) * x, nil }, 0, 2, growNo, 0.125)
	require(t, !(e != nil || !near(y, 0.5, 4)), y, e)
}

func TestSolveEndsAndNoValue(t *testing.T) {
	for _, v := range []float64{1, 2} {
		x, e := solveMonotone(func(x float64) (float64, error) { return x + 1, nil }, 0, 1, growNo, v)
		require(t, !(e != nil || x != v-1), x, e)
	}
	_, e := solveMonotone(func(x float64) (float64, error) { return x, nil }, 0, 1, growNo, 2)
	require(t, errors.Is(e, ErrNoValue), e)
}

func TestSolveGrowth(t *testing.T) {
	x, e := solveMonotone(func(x float64) (float64, error) { return x, nil }, 1, 2, growUp, 1e300)
	require(t, !(e != nil || !near(x, 1e300, 4)), x, e)
	_, e = solveMonotone(func(x float64) (float64, error) { return x / (1 + x), nil }, 1, 2, growUp, 1.5)
	require(t, errors.Is(e, ErrNoValue), e)
	x, e = solveMonotone(func(x float64) (float64, error) { return 1 / x, nil }, 0.5, 1, growDown, 1e30)
	require(t, !(e != nil || !near(x, 1e-30, 4)), x, e)
	_, e = solveMonotone(func(x float64) (float64, error) { return x + 1, nil }, 0.5, 1, growDown, 0.5)
	require(t, errors.Is(e, ErrNoValue), e)
}

func TestSolveErrorsPassThrough(t *testing.T) {
	want := &NoConvergenceError{Reason: "test"}
	_, e := solveMonotone(func(x float64) (float64, error) {
		if x > 0.5 {
			return 0, want
		}
		return x, nil
	}, 0, 1, growNo, 0.25)
	require(t, errors.Is(e, want), e)
}

func TestSolveStepFunctionStopsAtTheJump(t *testing.T) {
	x, e := solveMonotone(func(x float64) (float64, error) {
		if x < 1.0/3 {
			return 0, nil
		}
		return 1, nil
	}, 0, 1, growNo, 0.5)
	require(t, !(e != nil || !near(x, 1.0/3, 4)), x, e)
}
