package hthx

import (
	"errors"
	"math"
	"testing"
)

// fdCase is one function for the central-difference test: the plain call
// (output k) and a point.
type fdCase struct {
	name  string
	n     int
	x     []float64
	plain func(v []float64) ([]float64, error)
	prop  func(v, s []float64, c [][]float64) ([]Result[float64], error)
	tol   float64
}

func one(f func(v, s []float64, c [][]float64) (Result[float64], error)) func(v, s []float64, c [][]float64) ([]Result[float64], error) {
	return func(v, s []float64, c [][]float64) ([]Result[float64], error) {
		r, err := f(v, s, c)
		return []Result[float64]{r}, err
	}
}

func two(f func(v, s []float64, c [][]float64) ([2]Result[float64], error)) func(v, s []float64, c [][]float64) ([]Result[float64], error) {
	return func(v, s []float64, c [][]float64) ([]Result[float64], error) {
		r, err := f(v, s, c)
		return r[:], err
	}
}

func scalar(f func(v []float64) (float64, error)) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) { x, e := f(v); return []float64{x}, e }
}

func pair(f func(v []float64) ([2]float64, error)) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) { x, e := f(v); return x[:], e }
}

func fdCases() []fdCase {
	arr := ShellTube(2)
	return []fdCase{
		{"counterflow_ntu", 2, []float64{0.6, 0.5}, scalar(func(v []float64) (float64, error) { return CounterflowNtu(v[0], v[1]) }), one(CounterflowNtuPropagate[float64]), 1e-7},
		{"parallel_flow_ntu", 2, []float64{0.3, 0.5}, scalar(func(v []float64) (float64, error) { return ParallelFlowNtu(v[0], v[1]) }), one(ParallelFlowNtuPropagate[float64]), 1e-7},
		{"phase_change_ntu", 1, []float64{0.4}, scalar(func(v []float64) (float64, error) { return PhaseChangeNtu(v[0]) }), one(PhaseChangeNtuPropagate[float64]), 1e-7},
		{"counterflow_lmtd", 4, []float64{100, 60, 20, 50}, scalar(func(v []float64) (float64, error) { return CounterflowLmtd(v[0], v[1], v[2], v[3]) }), one(CounterflowLmtdPropagate[float64]), 1e-7},
		{"parallel_flow_lmtd", 4, []float64{100, 60, 20, 40}, scalar(func(v []float64) (float64, error) { return ParallelFlowLmtd(v[0], v[1], v[2], v[3]) }), one(ParallelFlowLmtdPropagate[float64]), 1e-7},
		{"p_and_r", 4, []float64{20, 50, 100, 60}, pair(func(v []float64) ([2]float64, error) { return PAndR(v[0], v[1], v[2], v[3]) }), two(PAndRPropagate[float64]), 1e-7},
		{"mtd_counterflow", 4, []float64{100, 60, 20, 50}, scalar(func(v []float64) (float64, error) {
			return MeanTemperatureDifference(Counterflow(), v[0], v[1], v[2], v[3])
		}), one(func(v, s []float64, c [][]float64) (Result[float64], error) {
			return MeanTemperatureDifferencePropagate(Counterflow(), v, s, c)
		}), 1e-7},
		{"mtd_parallel", 4, []float64{100, 60, 20, 40}, scalar(func(v []float64) (float64, error) {
			return MeanTemperatureDifference(ParallelFlow(), v[0], v[1], v[2], v[3])
		}), one(func(v, s []float64, c [][]float64) (Result[float64], error) {
			return MeanTemperatureDifferencePropagate(ParallelFlow(), v, s, c)
		}), 1e-6},
		{"mtd_shell", 4, []float64{100, 60, 20, 50}, scalar(func(v []float64) (float64, error) {
			return MeanTemperatureDifference(arr, v[0], v[1], v[2], v[3])
		}), one(func(v, s []float64, c [][]float64) (Result[float64], error) {
			return MeanTemperatureDifferencePropagate(arr, v, s, c)
		}), 1e-6},
		{"ua_shell", 5, []float64{100, 60, 20, 50, 1000}, scalar(func(v []float64) (float64, error) {
			return UaFromTemperatures(arr, v[0], v[1], v[2], v[3], v[4])
		}), one(func(v, s []float64, c [][]float64) (Result[float64], error) {
			return UaFromTemperaturesPropagate(arr, v, s, c)
		}), 1e-6},
		{"ua_counterflow", 5, []float64{100, 60, 20, 50, 1000}, scalar(func(v []float64) (float64, error) {
			return UaFromTemperatures(Counterflow(), v[0], v[1], v[2], v[3], v[4])
		}), one(func(v, s []float64, c [][]float64) (Result[float64], error) {
			return UaFromTemperaturesPropagate(Counterflow(), v, s, c)
		}), 1e-7},
		{"counterflow_temperatures_at", 6, []float64{100, 20, 2, 3, 4, 0.5}, pair(func(v []float64) ([2]float64, error) {
			return CounterflowTemperaturesAt(v[0], v[1], v[2], v[3], v[4], v[5])
		}), two(CounterflowTemperaturesAtPropagate[float64]), 1e-7},
		{"counterflow_temperatures_at_hotmax", 6, []float64{100, 20, 3, 2, 4, 0.5}, pair(func(v []float64) ([2]float64, error) {
			return CounterflowTemperaturesAt(v[0], v[1], v[2], v[3], v[4], v[5])
		}), two(CounterflowTemperaturesAtPropagate[float64]), 1e-7},
		{"parallel_flow_temperatures_at", 6, []float64{100, 20, 2, 3, 4, 0.5}, pair(func(v []float64) ([2]float64, error) {
			return ParallelFlowTemperaturesAt(v[0], v[1], v[2], v[3], v[4], v[5])
		}), two(ParallelFlowTemperaturesAtPropagate[float64]), 1e-7},
	}
}

// TestUncertainHxGradients: each gradient against a central difference of the
// plain call, and the value has the bits of the plain call.
func TestUncertainHxGradients(t *testing.T) {
	for _, c := range fdCases() {
		t.Run(c.name, func(t *testing.T) {
			s := make([]float64, c.n)
			for i := range s {
				s[i] = 0.01
			}
			res, err := c.prop(c.x, s, nil)
			if err != nil {
				t.Fatal(err)
			}
			plain, perr := c.plain(c.x)
			if perr != nil {
				t.Fatal(perr)
			}
			for k, r := range res {
				if r.Value != plain[k] {
					t.Errorf("output %d: value %v, plain %v", k, r.Value, plain[k])
				}
				for i := 0; i < c.n; i++ {
					h := 1e-5 * math.Max(math.Abs(c.x[i]), 1)
					up, dn := append([]float64(nil), c.x...), append([]float64(nil), c.x...)
					up[i] += h
					dn[i] -= h
					a, e1 := c.plain(up)
					b, e2 := c.plain(dn)
					if e1 != nil || e2 != nil {
						t.Fatal(e1, e2)
					}
					fd := (a[k] - b[k]) / (2 * h)
					if math.Abs(r.Gradient[i]-fd) > c.tol*math.Max(math.Abs(fd), 1e-3) {
						t.Errorf("output %d input %d: gradient %v, central difference %v", k, i, r.Gradient[i], fd)
					}
				}
			}
		})
	}
}

// TestUncertainHxExactAndLinked: exact inputs give std_dev 0; linked inputs use the matrix.
func TestUncertainHxExactAndLinked(t *testing.T) {
	for _, c := range fdCases() {
		t.Run(c.name, func(t *testing.T) {
			zero := make([]float64, c.n)
			r, err := c.prop(c.x, zero, nil)
			if err != nil || r[0].StdDev != 0 {
				t.Fatalf("exact: %v %v", r[0], err)
			}
			s := make([]float64, c.n)
			for i := range s {
				s[i] = 0.01
			}
			ind, ierr := c.prop(c.x, s, nil)
			if ierr != nil {
				t.Fatal(ierr)
			}
			corr := make([][]float64, c.n)
			for i := range corr {
				corr[i] = make([]float64, c.n)
				for j := range corr[i] {
					corr[i][j] = 0.5
				}
				corr[i][i] = 1
			}
			lin, err := c.prop(c.x, s, corr)
			if err != nil {
				t.Fatal(err)
			}
			g := ind[0].Gradient
			v := 0.0
			for i := range g {
				for j := range g {
					rij := 0.5
					if i == j {
						rij = 1
					}
					v += g[i] * g[j] * s[i] * s[j] * rij
				}
			}
			if want := math.Sqrt(v); math.Abs(lin[0].StdDev-want) > 1e-9*math.Max(want, 1e-12) {
				t.Errorf("linked std_dev %v, want %v", lin[0].StdDev, want)
			}
			bad := [][]float64{{1, 2}, {2, 1}}
			if c.n == 2 {
				if _, err := c.prop(c.x, s, bad); !errors.Is(err, ErrBadCorrelation) {
					t.Errorf("bad correlation: %v", err)
				}
			}
		})
	}
}

// TestUncertainHxLimitsAndErrors: near-limit warnings, plain-call errors, bad std_dev, U forms.
func TestUncertainHxLimitsAndErrors(t *testing.T) {
	r, err := CounterflowNtuU(Measured[float64]{0.99, 0.01}, Measured[float64]{0.5, 0})
	if err != nil || r.Warning != "near_limit: effectiveness" {
		t.Fatalf("%v %v", r, err)
	}
	// cr = 1: the slope in cr is the limit w^2 / 2
	g, err := CounterflowNtuPropagate([]float64{0.6, 1}, []float64{0.01, 0.01}, nil)
	if w := 0.6 / 0.4; err != nil || math.Abs(g.Gradient[1]-w*w/2) > 1e-12 || math.Abs(g.Gradient[0]-1/(0.4*0.4)) > 1e-12 {
		t.Fatalf("cr=1 gradient %v %v", g.Gradient, err)
	}
	if _, err := PhaseChangeNtuU(Measured[float64]{1, 0.01}); err == nil {
		t.Fatal("effectiveness 1 must fail as the plain call")
	}
	if _, err := ParallelFlowNtuU(Measured[float64]{0.3, -1}, Exact(0.5)); !errors.Is(err, ErrBadStdDev) {
		t.Fatalf("bad std_dev: %v", err)
	}
}

// TestUncertainHxSeamsAndTemperatures: end-difference seam, P and R, mean, UA.
func TestUncertainHxSeamsAndTemperatures(t *testing.T) {
	// end difference seam of the LMTD: dt_a = dt_b
	l, err := CounterflowLmtdU(Measured[float64]{100, 0.5}, Measured[float64]{60, 0.5}, Measured[float64]{20, 0.5}, Measured[float64]{60, 0.5})
	if err != nil || l.Warning != "near_limit: t_hot_in" {
		t.Fatalf("seam: %v %v", l, err)
	}
	if _, err = ParallelFlowLmtdU(Exact(100.0), Exact(60.0), Exact(20.0), Exact(70.0)); err == nil {
		t.Fatal("negative end difference must fail")
	}
	pr, err := PAndRU(Measured[float64]{20, 0.1}, Measured[float64]{50, 0.1}, Measured[float64]{100, 0.1}, Measured[float64]{60, 0.1})
	if err != nil || pr[0].Gradient != nil || pr[1].StdDev <= 0 {
		t.Fatalf("p_and_r %v %v", pr, err)
	}
	if _, err = PAndRU(Exact(20.0), Exact(10.0), Exact(100.0), Exact(60.0)); err == nil {
		t.Fatal("P below 0 must fail")
	}
	m, err := MeanTemperatureDifferenceU(ShellTube(2), Exact(100.0), Exact(60.0), Exact(20.0), Exact(50.0))
	if err != nil || m.StdDev != 0 {
		t.Fatalf("mtd %v %v", m, err)
	}
	if _, err := UaFromTemperaturesU(Counterflow(), Exact(100.0), Exact(60.0), Exact(20.0), Exact(50.0), Exact(-1.0)); err == nil {
		t.Fatal("negative duty must fail")
	}
}

// TestUncertainHxProfiles: the seam c_hot = c_cold and the range of z.
func TestUncertainHxProfiles(t *testing.T) {
	// profiles: seam c_hot = c_cold is a corner; z limit
	h, err := CounterflowTemperaturesAtU(Exact(100.0), Exact(20.0), Measured[float64]{3, 0.05}, Measured[float64]{3, 0.05}, Exact(4.0), Exact(0.5))
	if err != nil || h[0].Warning != "near_limit: c_hot" || h[0].StdDev <= 0 {
		t.Fatalf("profile seam %v %v", h, err)
	}
	p, err := ParallelFlowTemperaturesAtU(Exact(100.0), Exact(20.0), Exact(2.0), Exact(3.0), Exact(4.0), Measured[float64]{0.99, 0.01})
	if err != nil || p[1].Warning != "near_limit: z" {
		t.Fatalf("profile z %v %v", p, err)
	}
	if _, err := CounterflowTemperaturesAtU(Exact(100.0), Exact(20.0), Exact(2.0), Exact(3.0), Exact(4.0), Exact(2.0)); err == nil {
		t.Fatal("z outside [0,1] must fail")
	}
}
