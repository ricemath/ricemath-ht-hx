package hthx

import (
	"math"
	"testing"
)

// TestShellFJXForms checks, for each new shell form, that the uncertain value has the
// bits of the plain call, that the gradient matches a central difference, that the
// variance uses the correlation matrix, and that the U and Propagate forms agree.
func TestShellFJXForms(t *testing.T) {
	type fn struct {
		name  string
		plain func(a, b float64) (float64, error)
		prop  func(v, s []float64, c [][]float64) (Result[float64], error)
		u     func(a, b Measured[float64]) (Result[float64], error)
		x     [2]float64
	}
	cases := []fn{
		{"ShellFP", ShellFP[float64], ShellFPPropagate[float64], ShellFPU[float64], [2]float64{1.2, 0.6}},
		{"ShellFNtu1", ShellFNtu1[float64], ShellFNtu1Propagate[float64], ShellFNtu1U[float64], [2]float64{0.4, 0.6}},
		{"ShellFCorrectionFactor", ShellFCorrectionFactor[float64], ShellFCorrectionFactorPropagate[float64], ShellFCorrectionFactorU[float64], [2]float64{0.4, 0.6}},
		{"ShellJP", ShellJP[float64], ShellJPPropagate[float64], ShellJPU[float64], [2]float64{1.2, 0.6}},
		{"ShellJNtu1", ShellJNtu1[float64], ShellJNtu1Propagate[float64], ShellJNtu1U[float64], [2]float64{0.4, 0.6}},
		{"ShellJCorrectionFactor", ShellJCorrectionFactor[float64], ShellJCorrectionFactorPropagate[float64], ShellJCorrectionFactorU[float64], [2]float64{0.4, 0.6}},
		{"ShellXP", ShellXP[float64], ShellXPPropagate[float64], ShellXPU[float64], [2]float64{1.2, 0.6}},
		{"ShellXNtu1", ShellXNtu1[float64], ShellXNtu1Propagate[float64], ShellXNtu1U[float64], [2]float64{0.4, 0.6}},
		{"ShellXCorrectionFactor", ShellXCorrectionFactor[float64], ShellXCorrectionFactorPropagate[float64], ShellXCorrectionFactorU[float64], [2]float64{0.4, 0.6}},
		{"ShellJ2P", ShellJ2P[float64], ShellJ2PPropagate[float64], ShellJ2PU[float64], [2]float64{1.2, 0.6}},
		{"ShellJ2Ntu1", ShellJ2Ntu1[float64], ShellJ2Ntu1Propagate[float64], ShellJ2Ntu1U[float64], [2]float64{0.4, 0.6}},
		{"ShellJ2CorrectionFactor", ShellJ2CorrectionFactor[float64], ShellJ2CorrectionFactorPropagate[float64], ShellJ2CorrectionFactorU[float64], [2]float64{0.4, 0.6}},
		{"CrossflowBothMixedCorrectionFactor", CrossflowBothMixedCorrectionFactor[float64], CrossflowBothMixedCorrectionFactorPropagate[float64], CrossflowBothMixedCorrectionFactorU[float64], [2]float64{0.3, 0.7}},
	}
	for _, c := range cases {
		want, err := c.plain(c.x[0], c.x[1])
		if err != nil {
			t.Errorf("%s: plain call %v", c.name, err)
			continue
		}
		sd := []float64{0.01 * math.Abs(c.x[0]), 0.01 * math.Abs(c.x[1])}
		for _, rho := range []float64{0, 0.6} {
			corr := [][]float64{{1, rho}, {rho, 1}}
			res, perr := c.prop(c.x[:], sd, corr)
			if perr != nil {
				t.Errorf("%s: propagate %v", c.name, perr)
				continue
			}
			if math.Float64bits(res.Value) != math.Float64bits(want) {
				t.Errorf("%s: value bits differ", c.name)
			}
			g := make([]float64, 2)
			for i := range g {
				h := 1e-6 * math.Max(math.Abs(c.x[i]), 1e-3)
				lo, hi := c.x, c.x
				lo[i] -= h
				hi[i] += h
				a, aerr := c.plain(lo[0], lo[1])
				b, berr := c.plain(hi[0], hi[1])
				if aerr != nil || berr != nil {
					t.Fatal(aerr, berr)
				}
				g[i] = (b - a) / (2 * h)
				if math.Abs(res.Gradient[i]-g[i]) > 1e-5*math.Max(1, math.Abs(g[i])) {
					t.Errorf("%s: gradient[%d] %g, difference %g", c.name, i, res.Gradient[i], g[i])
				}
			}
			v := g[0]*g[0]*sd[0]*sd[0] + g[1]*g[1]*sd[1]*sd[1] + 2*rho*g[0]*g[1]*sd[0]*sd[1]
			if math.Abs(res.StdDev-math.Sqrt(v)) > 1e-5*math.Sqrt(v) {
				t.Errorf("%s rho %g: std_dev %g want %g", c.name, rho, res.StdDev, math.Sqrt(v))
			}
		}
		ru, err := c.u(Measured[float64]{c.x[0], sd[0]}, Measured[float64]{c.x[1], sd[1]})
		rp, rerr := c.prop(c.x[:], sd, nil)
		if rerr != nil {
			t.Fatal(rerr)
		}
		if err != nil || ru.Value != rp.Value || ru.StdDev != rp.StdDev {
			t.Errorf("%s: U and Propagate differ (%v)", c.name, err)
		}
		if _, err := c.u(Measured[float64]{c.x[0], -1}, Measured[float64]{c.x[1], 0}); err == nil {
			t.Errorf("%s: negative std_dev not rejected", c.name)
		}
	}
}
