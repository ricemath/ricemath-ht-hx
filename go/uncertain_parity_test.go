package hthx

import (
	"errors"
	"math"
	"testing"
)

// TestRustParity runs the error, warning and unavailable cases of the Rust
// tests for the in-scope functions that have a seam, and checks the same kind.
func TestRustParity(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	cf := func(a, b Measured[float64]) func() (Result[float64], error) {
		return func() (Result[float64], error) { return CounterflowEffectivenessU(a, b) }
	}
	lm := func(a, b Measured[float64]) func() (Result[float64], error) {
		return func() (Result[float64], error) { return LogMeanTemperatureDifferenceU(a, b) }
	}
	cases := []struct {
		name string
		run  func() (Result[float64], error)
		kind error
		warn string
	}{
		{"cf bad std_dev", cf(m(1, -1), m(0.5, 0)), ErrBadStdDev, ""},
		{"cf cr out of range", cf(m(1, 0.1), m(1.5, 0.1)), ErrInvalidInput, ""},
		{"cf ntu negative", cf(m(-1, 0.1), m(0.5, 0.1)), ErrInvalidInput, ""},
		{"cf near cr 1", cf(m(2, 0.01), m(1, 0.01)), nil, "near_limit: cr"},
		{"cf far", cf(m(2, 0.01), m(0.3, 0.01)), nil, ""},
		{"lmtd bad std_dev", lm(m(40, math.NaN()), m(20, 1)), ErrBadStdDev, ""},
		{"lmtd zero", lm(m(0, 1), m(20, 1)), ErrInvalidInput, ""},
		{"lmtd equal", lm(m(40, 1), m(40, 1)), nil, "near_limit: dt_a"},
		{"lmtd far", lm(m(40, 0.1), m(20, 0.1)), nil, ""},
	}
	for _, c := range cases {
		r, err := c.run()
		if c.kind != nil {
			if !errors.Is(err, c.kind) {
				t.Errorf("%s: got %v want kind %v", c.name, err, c.kind)
			}
			continue
		}
		if err != nil || r.Warning != c.warn {
			t.Errorf("%s: got %v (%v) want warning %q", c.name, r, err, c.warn)
		}
	}
	_, err := LogMeanTemperatureDifferencePropagate([]float64{40, 20}, []float64{1, 1}, [][]float64{{1, 2}, {2, 1}})
	if !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("correlation: %v", err)
	}
}
