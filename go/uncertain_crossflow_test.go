package hthx

import (
	"errors"
	"math"
	"testing"
)

type cfCase struct {
	name  string
	x     []float64
	plain func(a, b float64) (float64, error)
	prop  func(v, s []float64, c [][]float64) (Result[float64], error)
	u     func(a, b Measured[float64]) (Result[float64], error)
}

func cfCases() []cfCase {
	return []cfCase{
		{"unmixed_eff", []float64{1.7, 0.6}, CrossflowUnmixedEffectiveness[float64], CrossflowUnmixedEffectivenessPropagate[float64], CrossflowUnmixedEffectivenessU[float64]},
		{"unmixed_approx", []float64{1.7, 0.6}, CrossflowUnmixedEffectivenessApprox[float64], CrossflowUnmixedEffectivenessApproxPropagate[float64], CrossflowUnmixedEffectivenessApproxU[float64]},
		{"unmixed_ntu", []float64{0.5, 0.6}, CrossflowUnmixedNtu[float64], CrossflowUnmixedNtuPropagate[float64], CrossflowUnmixedNtuU[float64]},
		{"cmax_eff", []float64{1.7, 0.6}, CrossflowCmaxMixedEffectiveness[float64], CrossflowCmaxMixedEffectivenessPropagate[float64], CrossflowCmaxMixedEffectivenessU[float64]},
		{"cmin_eff", []float64{1.7, 0.6}, CrossflowCminMixedEffectiveness[float64], CrossflowCminMixedEffectivenessPropagate[float64], CrossflowCminMixedEffectivenessU[float64]},
		{"both_eff", []float64{1.7, 0.6}, CrossflowBothMixedEffectiveness[float64], CrossflowBothMixedEffectivenessPropagate[float64], CrossflowBothMixedEffectivenessU[float64]},
		{"both_eff_series", []float64{0.05, 0.6}, CrossflowBothMixedEffectiveness[float64], CrossflowBothMixedEffectivenessPropagate[float64], CrossflowBothMixedEffectivenessU[float64]},
		{"cmax_ntu", []float64{0.5, 0.6}, CrossflowCmaxMixedNtu[float64], CrossflowCmaxMixedNtuPropagate[float64], CrossflowCmaxMixedNtuU[float64]},
		{"cmin_ntu", []float64{0.5, 0.6}, CrossflowCminMixedNtu[float64], CrossflowCminMixedNtuPropagate[float64], CrossflowCminMixedNtuU[float64]},
		{"both_ntu", []float64{0.5, 0.6}, CrossflowBothMixedNtu[float64], CrossflowBothMixedNtuPropagate[float64], CrossflowBothMixedNtuU[float64]},
	}
}

func centralDiff(f func(a, b float64) (float64, error), x []float64, i int) float64 {
	h := 1e-6 * math.Max(math.Abs(x[i]), 0.1)
	at := func(d float64) float64 {
		y := []float64{x[0], x[1]}
		y[i] += d
		r, err := f(y[0], y[1])
		if err != nil {
			panic(err)
		}
		return r
	}
	return (at(h) - at(-h)) / (2 * h)
}

// TestCrossflowGradientsMatchCentralDifference: each gradient against a central
// difference of the plain call; the value has the bits of the plain call.
func TestCrossflowGradientsMatchCentralDifference(t *testing.T) {
	for _, c := range cfCases() {
		r, err := c.prop(c.x, []float64{0.01, 0.01}, nil)
		if err != nil {
			t.Fatalf("%s: %v", c.name, err)
		}
		want, werr := c.plain(c.x[0], c.x[1])
		if werr != nil {
			t.Fatalf("%s: %v", c.name, werr)
		}
		if math.Float64bits(r.Value) != math.Float64bits(want) {
			t.Errorf("%s: value bits differ", c.name)
		}
		for i := 0; i < 2; i++ {
			fd := centralDiff(c.plain, c.x, i)
			if math.Abs(r.Gradient[i]-fd) > 1e-6*math.Max(math.Abs(fd), 1e-3) {
				t.Errorf("%s: gradient %d got %v want %v", c.name, i, r.Gradient[i], fd)
			}
		}
		u, err := c.u(Measured[float64]{Value: c.x[0], StdDev: 0.01}, Measured[float64]{Value: c.x[1], StdDev: 0.01})
		if err != nil || u.Gradient != nil || u.StdDev != r.StdDev {
			t.Errorf("%s: U form differs: %+v %v", c.name, u, err)
		}
	}
}

// TestCrossflowExactInputs: an exact input adds no variance.
func TestCrossflowExactInputs(t *testing.T) {
	for _, c := range cfCases() {
		u, err := c.u(Exact(c.x[0]), Exact(c.x[1]))
		if err != nil || u.StdDev != 0 {
			t.Errorf("%s: %+v %v", c.name, u, err)
		}
		g, gerr := c.prop(c.x, []float64{0.02, 0}, nil)
		if gerr != nil {
			t.Fatalf("%s: %v", c.name, gerr)
		}
		want := 0.02 * math.Abs(g.Gradient[0])
		if math.Abs(g.StdDev-want) > 1e-12*math.Max(want, 1e-12) {
			t.Errorf("%s: std dev %v want %v", c.name, g.StdDev, want)
		}
	}
}

// TestCrossflowCorrelation: linked inputs change the variance as g^T C g predicts.
func TestCrossflowCorrelation(t *testing.T) {
	r := [][]float64{{1, 0.7}, {0.7, 1}}
	s := []float64{0.01, 0.02}
	for _, c := range cfCases() {
		a, aerr := c.prop(c.x, s, nil)
		if aerr != nil {
			t.Fatalf("%s: %v", c.name, aerr)
		}
		b, err := c.prop(c.x, s, r)
		if err != nil {
			t.Fatal(err)
		}
		g := a.Gradient
		want := math.Sqrt(g[0]*g[0]*s[0]*s[0] + g[1]*g[1]*s[1]*s[1] + 2*0.7*g[0]*g[1]*s[0]*s[1])
		if math.Abs(b.StdDev-want) > 1e-12*math.Max(want, 1e-12) {
			t.Errorf("%s: got %v want %v", c.name, b.StdDev, want)
		}
	}
	bad := [][]float64{{1, 2}, {2, 1}}
	_, err := CrossflowCmaxMixedNtuPropagate([]float64{0.5, 0.6}, s, bad)
	if !errors.Is(err, ErrBadCorrelation) {
		t.Errorf("bad correlation: %v", err)
	}
}

// TestCrossflowLimits: errors of the plain call, the near-limit warning, the
// bad standard deviation and the infinite slope of the approximation at ntu = 0.
func TestCrossflowLimits(t *testing.T) {
	if _, err := CrossflowUnmixedEffectivenessPropagate([]float64{2e6, 0.5}, []float64{0, 0}, nil); err == nil {
		t.Error("ntu above 1e6 must fail")
	}
	if _, err := CrossflowCmaxMixedNtuU(Exact(0.99), Exact(1.0)); err == nil {
		t.Error("cmax ntu above the largest effectiveness must fail")
	}
	r, err := CrossflowCmaxMixedEffectivenessPropagate([]float64{1, 0.99}, []float64{0, 0.01}, nil)
	if err != nil || r.Warning != "near_limit: cr" {
		t.Errorf("near cr = 1: %+v %v", r, err)
	}
	if _, err = CrossflowCminMixedNtuPropagate([]float64{0.5, 0.5}, []float64{-1, 0}, nil); !errors.Is(err, ErrBadStdDev) {
		t.Errorf("bad std dev: %v", err)
	}
	if _, err = CrossflowUnmixedEffectivenessApproxPropagate([]float64{0, 0.5}, []float64{0.01, 0}, nil); !errors.Is(err, ErrUnavailable) {
		t.Errorf("approx at ntu 0 with a std dev: %v", err)
	}
	if u, uerr := CrossflowUnmixedEffectivenessApproxU(Exact(0.0), Exact(0.5)); uerr != nil || u.StdDev != 0 {
		t.Errorf("approx at ntu 0, exact: %+v %v", u, uerr)
	}
	if _, err = CrossflowUnmixedEffectivenessPropagate([]float64{1}, []float64{0}, nil); err == nil {
		t.Error("wrong length must fail")
	}
}

// TestCrossflowBothMixedPeak: one Result for each output; gradient against a
// central difference of the plain peak; exact input; cr = 0 is an error.
func TestCrossflowBothMixedPeak(t *testing.T) {
	for _, cr := range []float64{0.3, 0.6, 0.9} {
		p, err := CrossflowBothMixedPeakPropagate([]float64{cr}, []float64{0.01}, nil)
		if err != nil {
			t.Fatal(err)
		}
		want, werr := CrossflowBothMixedPeak(cr)
		h := 1e-6
		hi, herr := CrossflowBothMixedPeak(cr + h)
		lo, lerr := CrossflowBothMixedPeak(cr - h)
		if werr != nil || herr != nil || lerr != nil {
			t.Fatal(werr, herr, lerr)
		}
		for k := 0; k < 2; k++ {
			fd := (hi[k] - lo[k]) / (2 * h)
			if p[k].Value != want[k] || math.Abs(p[k].Gradient[0]-fd) > 1e-5*math.Max(math.Abs(fd), 1e-3) {
				t.Errorf("cr %v output %d: %+v want %v %v", cr, k, p[k], want[k], fd)
			}
		}
		u, uerr := CrossflowBothMixedPeakU(Measured[float64]{Value: cr, StdDev: 0.01})
		if uerr != nil || u[0].Gradient != nil || u[1].StdDev != p[1].StdDev {
			t.Errorf("U form: %+v %v", u, uerr)
		}
		e, eerr := CrossflowBothMixedPeakU(Exact(cr))
		if eerr != nil {
			t.Fatal(eerr)
		}
		if e[0].StdDev != 0 || e[1].StdDev != 0 {
			t.Errorf("exact input: %+v", e)
		}
	}
	if _, err := CrossflowBothMixedPeakU(Exact(0.0)); err == nil {
		t.Error("cr = 0 has no peak")
	}
	if _, err := CrossflowBothMixedPeakPropagate([]float64{0.5, 0.5}, []float64{0, 0}, nil); err == nil {
		t.Error("wrong length must fail")
	}
}
