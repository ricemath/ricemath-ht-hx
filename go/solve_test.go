package hthx

import (
	"errors"
	"testing"
)

func TestSolveReplay(t *testing.T) {
	identity := func(x float64) (float64, error) { return x, nil }
	reciprocal := func(x float64) (float64, error) { return 1 / x, nil }
	offset := func(x float64) (float64, error) { return x + 1, nil }
	for _, c := range []struct {
		name                 string
		f                    func(float64) (float64, error)
		lo, hi, target, want float64
		grow                 growth
		err                  error
	}{
		{"rising", func(x float64) (float64, error) { return float64(x*x) + x, nil }, 0, 10, 6, 2, growNo, nil},
		{"falling", reciprocal, 0.25, 4, 3, 1.0 / 3, growNo, nil},
		{"lo", offset, 0, 1, 1, 0, growNo, nil},
		{"hi", offset, 0, 1, 2, 1, growNo, nil},
		{"no value", identity, 0, 1, 2, 0, growNo, ErrNoValue},
		{"growth up", identity, 1, 2, 1e300, 1e300, growUp, nil},
		{"growth overflow", func(x float64) (float64, error) { return x / (1 + x), nil }, 1, 2, 1.5, 0, growUp, ErrNoValue},
		{"growth down", reciprocal, 0.5, 1, 1e30, 1e-30, growDown, nil},
		{"growth underflow", offset, 0.5, 1, 0.5, 0, growDown, ErrNoValue},
	} {
		x, e := solveMonotone(c.f, c.lo, c.hi, c.grow, c.target)
		require(t, errors.Is(e, c.err) && (e != nil || near(x, c.want, 4)), c.name, x, e)
	}
	require(t, near(must(solveMonotone(func(x float32) (float32, error) { return float32(x*x) * x, nil }, 0, 2, growNo, 0.125)), 0.5, 4), "float32")
	want := &NoConvergenceError{Reason: "test"}
	f := func(x float64) (float64, error) {
		if x > 0.5 {
			return 0, want
		}
		return x, nil
	}
	_, e := solveMonotone(f, 0, 1, growNo, 0.25)
	require(t, errors.Is(e, want), e)
	step := func(x float64) (float64, error) {
		if x < 1.0/3 {
			return 0, nil
		}
		return 1, nil
	}
	require(t, near(must(solveMonotone(step, 0, 1, growNo, 0.5)), 1.0/3, 4), "jump")
}
