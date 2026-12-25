package hthx

import (
	"errors"
	"math"
	"testing"
)

func TestSeamCorner(t *testing.T) {
	// cr = 1 within 2 std_dev: both sides are one function, so s is 0.
	r, err := CounterflowEffectivenessU(Measured[float64]{2, 0.02}, Measured[float64]{1, 0.01})
	if err != nil || r.Err != nil {
		t.Fatalf("%v %v", err, r.Err)
	}
	if r.Warning != "near_limit: cr" {
		t.Fatalf("warning %q", r.Warning)
	}
	p, perr := CounterflowEffectivenessPropagate([]float64{2, 0.99}, []float64{0.02, 0.01}, nil)
	if perr != nil {
		t.Fatal(perr)
	}
	g := p.Gradient
	want := math.Hypot(g[0]*0.02, g[1]*0.01)
	if math.Abs(p.StdDev-want) > 1e-12*want || p.Warning == "" {
		t.Fatalf("std_dev %v, from gradient %v", p.StdDev, want)
	}
	// slope at the seam: -ntu^2 / (2 (1 + ntu)^2)
	if math.Abs(g[1]+4.0/18) > 1e-2 {
		t.Fatalf("gradient %v", g)
	}
	l, err := LogMeanTemperatureDifferenceU(Measured[float64]{40, 0.4}, Measured[float64]{40, 0.4})
	if err != nil || l.Warning != "near_limit: dt_a" || math.Abs(l.StdDev-0.4*math.Sqrt(0.5)) > 1e-12 {
		t.Fatalf("lmtd %v %v", l, err)
	}
	lp, lerr := LogMeanTemperatureDifferencePropagate([]float64{40, 40.2}, []float64{0.4, 0.4}, nil)
	if lerr != nil {
		t.Fatal(lerr)
	}
	v := lp.Gradient[0]*0.4*lp.Gradient[0]*0.4 + lp.Gradient[1]*0.4*lp.Gradient[1]*0.4
	if math.Abs(lp.StdDev*lp.StdDev-v) > 1e-12 {
		t.Fatalf("variance %v vs %v", lp.StdDev*lp.StdDev, v)
	}
}

// stepModel is a test function with a jump: f = x for y < 0 and x + step for
// y >= 0, and a second output g = 2x without a step.
func stepModel(step float64) seamModel {
	return seamModel{
		seams: []seamDef{{name: "y", coef: []float64{0, 1}}},
		eval: func(v []float64, sides []int) ([]float64, [][]float64, error) {
			f := v[0] + float64(sides[0])*step
			return []float64{f, 2 * v[0]}, [][]float64{{1, 0}, {2, 0}}, nil
		},
	}
}

func TestSeamCornerLinkedInputs(t *testing.T) {
	s := []float64{0.05, 0.02}
	_, side := counterflowEffectivenessGrad(2, 1)
	for _, rho := range []float64{0.6, -0.4} {
		r := [][]float64{{1, rho}, {rho, 1}}
		got, err := CounterflowEffectivenessPropagate([]float64{2, 1}, s, r)
		if err != nil {
			t.Fatal(err)
		}
		sd := math.Sqrt(side[0]*side[0]*s[0]*s[0] + side[1]*side[1]*s[1]*s[1] + 2*rho*side[0]*side[1]*s[0]*s[1])
		if got.StdDev < sd*(1-1e-12) {
			t.Fatalf("std_dev %v below side %v", got.StdDev, sd)
		}
		if math.Abs(got.Gradient[0]-side[0]) > 1e-12 || math.Abs(got.Gradient[1]-side[1]) > 1e-12 {
			t.Fatalf("gradient %v", got.Gradient)
		}
	}
}

func TestSeamCombinations(t *testing.T) {
	// two seams near; the four sides give slopes 1, 3, 5, 7 and the largest decides.
	m := seamModel{
		seams: []seamDef{{name: "a", coef: []float64{1, 0}}, {name: "b", coef: []float64{0, 1}}},
		eval: func(_ []float64, sides []int) ([]float64, [][]float64, error) {
			k := float64(1 + 2*sides[0] + 4*sides[1])
			return []float64{0}, [][]float64{{k, 0}}, nil
		},
	}
	res, err := seamPropagateN(func() ([]float64, error) { return []float64{0}, nil }, m,
		[]float64{0.01, 0.01}, []float64{0.1, 0.1}, nil, []limit{{"a", -9, 9}, {"b", -9, 9}})
	if err != nil {
		t.Fatal(err)
	}
	if math.Abs(res[0].StdDev-7*0.1) > 1e-12 || res[0].Warning != "near_limit: a" {
		t.Fatalf("%v", res[0])
	}
}

func TestSeamJump(t *testing.T) {
	m := stepModel(5)
	plain := func() ([]float64, error) { return []float64{0, 0}, nil }
	lim := []limit{{"x", -9, 9}, {"y", -9, 9}}
	res, err := seamPropagateN(plain, m, []float64{1, 0.01}, []float64{0.1, 0.1}, nil, lim)
	if err != nil {
		t.Fatal(err)
	}
	var un *UnavailableError
	if !math.IsNaN(res[0].Value) || !errors.As(res[0].Err, &un) || res[1].Err != nil || math.Abs(res[1].StdDev-0.2) > 1e-12 {
		t.Fatalf("%+v", res)
	}
	// a step below 0.01 u is a corner: std_dev = u + s
	res, serr := seamPropagateN(plain, stepModel(1e-4), []float64{1, 0.01}, []float64{0.1, 0.1}, nil, lim)
	if serr != nil {
		t.Fatal(serr)
	}
	if res[0].Err != nil || math.Abs(res[0].StdDev-(0.1+1e-4)) > 1e-12 {
		t.Fatalf("%+v", res[0])
	}
	// one output only: an error that errors.As can read
	one := seamModel{seams: m.seams, eval: func(v []float64, s []int) ([]float64, [][]float64, error) {
		a, b, e := m.eval(v, s)
		return a[:1], b[:1], e
	}}
	r1, err := seamPropagate(func() (float64, error) { return 0, nil }, one,
		[]float64{1, 0.01}, []float64{0.1, 0.1}, nil, lim)
	if !errors.As(err, &un) || !errors.Is(err, ErrUnavailable) || !math.IsNaN(r1.Value) {
		t.Fatalf("%v %v", r1, err)
	}
}
