package hthx

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainValueBits(t *testing.T) {
	for _, in := range [][2]float64{{0.5, 0.5}, {2, 0.3}, {3, 0.8}, {1.2, 0}} {
		want, err := ParallelFlowEffectiveness(in[0], in[1])
		if err != nil {
			t.Fatal(err)
		}
		got, err := ParallelFlowEffectivenessU(Measured[float64]{in[0], 0.01}, Measured[float64]{in[1], 0.01})
		if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) {
			t.Fatalf("%v: got %v want %v err %v", in, got.Value, want, err)
		}
		ex, err := ParallelFlowEffectivenessU(Exact(in[0]), Exact(in[1]))
		if err != nil || ex.StdDev != 0 || math.Float64bits(ex.Value) != math.Float64bits(want) {
			t.Fatalf("exact %v: %v %v", in, ex, err)
		}
	}
	for _, x := range []float64{0.2, 1.5, 4} {
		want, werr := PhaseChangeEffectiveness(x)
		if werr != nil {
			t.Fatal(werr)
		}
		got, err := PhaseChangeEffectivenessU(Measured[float64]{x, 0.01})
		if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) || got.StdDev <= 0 {
			t.Fatalf("%v: %v %v", x, got, err)
		}
		ex, eerr := PhaseChangeEffectivenessU(Exact(x))
		if eerr != nil {
			t.Fatal(eerr)
		}
		if ex.StdDev != 0 {
			t.Fatalf("exact std_dev %v", ex.StdDev)
		}
	}
	// float32 instances work too.
	if r, err := PhaseChangeEffectivenessU(Measured[float32]{1.5, 0.01}); err != nil || r.StdDev <= 0 {
		t.Fatalf("float32: %v %v", r, err)
	}
}

func TestUncertainValueBitsSeam(t *testing.T) {
	for _, in := range [][2]float64{{0.5, 0.5}, {2, 1}, {3, 0.99}, {1.2, 0}} {
		want, werr := CounterflowEffectiveness(in[0], in[1])
		if werr != nil {
			t.Fatal(werr)
		}
		got, err := CounterflowEffectivenessU(Measured[float64]{in[0], 0.01}, Measured[float64]{in[1], 0.01})
		if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) {
			t.Fatalf("%v: got %v want %v err %v", in, got.Value, want, err)
		}
	}
	for _, in := range [][2]float64{{40, 40}, {40, 20}, {5, 80}} {
		want, werr := LogMeanTemperatureDifference(in[0], in[1])
		if werr != nil {
			t.Fatal(werr)
		}
		got, err := LogMeanTemperatureDifferenceU(Measured[float64]{in[0], 0.2}, Measured[float64]{in[1], 0.2})
		if err != nil || math.Float64bits(got.Value) != math.Float64bits(want) {
			t.Fatalf("%v: got %v want %v err %v", in, got.Value, want, err)
		}
	}
}

func TestPropagateCorrelation(t *testing.T) {
	v := []float64{2, 0.3}
	s := []float64{0.05, 0.02}
	base, err := ParallelFlowEffectivenessPropagate(v, s, nil)
	if err != nil {
		t.Fatal(err)
	}
	id := [][]float64{{1, 0}, {0, 1}}
	same, err := ParallelFlowEffectivenessPropagate(v, s, id)
	if err != nil || same.StdDev != base.StdDev {
		t.Fatalf("identity: %v vs %v (%v)", same, base, err)
	}
	g := base.Gradient
	for _, rho := range []float64{0.6, -0.4} {
		r := [][]float64{{1, rho}, {rho, 1}}
		got, err := ParallelFlowEffectivenessPropagate(v, s, r)
		if err != nil {
			t.Fatal(err)
		}
		variance := 0.0
		for i := 0; i < 2; i++ {
			for j := 0; j < 2; j++ {
				variance += g[i] * g[j] * s[i] * s[j] * r[i][j]
			}
		}
		if math.Abs(got.StdDev-math.Sqrt(variance)) > 1e-15 {
			t.Fatalf("rho %v: %v vs %v", rho, got.StdDev, math.Sqrt(variance))
		}
	}
	for _, bad := range [][][]float64{{{1, 0.5}, {0.4, 1}}, {{2, 0}, {0, 1}}, {{1, 2}, {2, 1}}, {{1}}} {
		if _, err := ParallelFlowEffectivenessPropagate(v, s, bad); !errors.Is(err, ErrBadCorrelation) {
			t.Fatalf("matrix %v: %v", bad, err)
		}
	}
}

func TestNearLimitWarning(t *testing.T) {
	r, err := ParallelFlowEffectivenessU(Measured[float64]{1, 0.1}, Measured[float64]{0.9, 0.06})
	if err != nil || r.Err != nil {
		t.Fatalf("err %v %v", err, r.Err)
	}
	if r.StdDev <= 0 || !strings.Contains(r.Warning, "cr") || !strings.Contains(r.String(), "cr") {
		t.Fatalf("warning: %v", r)
	}
	r, rerr := PhaseChangeEffectivenessU(Measured[float64]{0.1, 0.06})
	if rerr != nil {
		t.Fatal(rerr)
	}
	if !strings.Contains(r.Warning, "ntu") {
		t.Fatalf("warning: %v", r)
	}
	r, rerr = PhaseChangeEffectivenessU(Measured[float64]{3, 0.06})
	if rerr != nil {
		t.Fatal(rerr)
	}
	if r.Warning != "" {
		t.Fatalf("unexpected warning: %v", r)
	}
	// A nominal value outside the range is an error, as in the plain call.
	_, err = PhaseChangeEffectivenessU(Measured[float64]{-1, 0.06})
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "ntu" {
		t.Fatalf("got %v", err)
	}
}

func TestUncertainErrors(t *testing.T) {
	for _, sd := range []float64{-0.1, math.Inf(1), math.NaN()} {
		_, err := ParallelFlowEffectivenessU(Measured[float64]{1, 0.1}, Measured[float64]{0.5, sd})
		var bad *BadStdDevError
		if !errors.As(err, &bad) || bad.Input != "cr" || !strings.Contains(err.Error(), "std_dev") ||
			!errors.Is(err, ErrBadStdDev) {
			t.Fatalf("sd %v: %v", sd, err)
		}
	}
	_, err := ParallelFlowEffectivenessU(Measured[float64]{1, 0.1}, Measured[float64]{1.5, 0.1})
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "cr" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	if _, err := PhaseChangeEffectivenessPropagate([]float64{1, 2}, []float64{0, 0}, nil); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("length: %v", err)
	}
}
