package hthx

import (
	"errors"
	"math"
	"os"
	"slices"
	"strconv"
	"strings"
	"testing"
)

type shellPair struct {
	name  string
	x     [2]float64
	plain func(a, b float64) (float64, error)
	prop  func(v, s []float64, c [][]float64) (Result[float64], error)
	u     func(a, b Measured[float64]) (Result[float64], error)
}

func shellPairs() []shellPair {
	out := []shellPair{
		{
			"ShellTubeEffectiveness",
			[2]float64{2, 0.5},
			func(a, b float64) (float64, error) { return ShellTubeEffectiveness(a, b, 3) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return ShellTubeEffectivenessPropagate(v, s, c, 3)
			},
			func(a, b Measured[float64]) (Result[float64], error) { return ShellTubeEffectivenessU(a, b, 3) },
		},
		{
			"ShellTubeNtu",
			[2]float64{0.5, 0.5},
			func(a, b float64) (float64, error) { return ShellTubeNtu(a, b, 2) },
			func(v, s []float64, c [][]float64) (Result[float64], error) { return ShellTubeNtuPropagate(v, s, c, 2) },
			func(a, b Measured[float64]) (Result[float64], error) { return ShellTubeNtuU(a, b, 2) },
		},
		{
			"SeriesCounterflowEffectiveness",
			[2]float64{0.5, 0.5},
			func(a, b float64) (float64, error) { return SeriesCounterflowEffectiveness(a, b, 3) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return SeriesCounterflowEffectivenessPropagate(v, s, c, 3)
			},
			func(a, b Measured[float64]) (Result[float64], error) { return SeriesCounterflowEffectivenessU(a, b, 3) },
		},
		{
			"SeriesCounterflowUnitEffectiveness",
			[2]float64{0.5, 0.5},
			func(a, b float64) (float64, error) { return SeriesCounterflowUnitEffectiveness(a, b, 3) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return SeriesCounterflowUnitEffectivenessPropagate(v, s, c, 3)
			},
			func(a, b Measured[float64]) (Result[float64], error) {
				return SeriesCounterflowUnitEffectivenessU(a, b, 3)
			},
		},
		{
			"SeriesParallelEffectiveness",
			[2]float64{0.3, 0.5},
			func(a, b float64) (float64, error) { return SeriesParallelEffectiveness(a, b, 3) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return SeriesParallelEffectivenessPropagate(v, s, c, 3)
			},
			func(a, b Measured[float64]) (Result[float64], error) { return SeriesParallelEffectivenessU(a, b, 3) },
		},
		{
			"SeriesParallelUnitEffectiveness",
			[2]float64{0.3, 0.5},
			func(a, b float64) (float64, error) { return SeriesParallelUnitEffectiveness(a, b, 3) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return SeriesParallelUnitEffectivenessPropagate(v, s, c, 3)
			},
			func(a, b Measured[float64]) (Result[float64], error) {
				return SeriesParallelUnitEffectivenessU(a, b, 3)
			},
		},
		{
			"ShellTubeCorrectionFactor/r1",
			[2]float64{0.3, 1},
			func(a, b float64) (float64, error) { return ShellTubeCorrectionFactor(a, b, 2) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return ShellTubeCorrectionFactorPropagate(v, s, c, 2)
			},
			func(a, b Measured[float64]) (Result[float64], error) { return ShellTubeCorrectionFactorU(a, b, 2) },
		},
		{
			"ShellTubeCorrectionFactor",
			[2]float64{0.3, 0.5},
			func(a, b float64) (float64, error) { return ShellTubeCorrectionFactor(a, b, 2) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return ShellTubeCorrectionFactorPropagate(v, s, c, 2)
			},
			func(a, b Measured[float64]) (Result[float64], error) { return ShellTubeCorrectionFactorU(a, b, 2) },
		},
	}
	return slices.Concat(out, shellArrangementPairs())
}

func shellArrangementPairs() []shellPair {
	arrs := map[string]Arrangement{
		"counterflow": Counterflow(), "parallel": ParallelFlow(), "shell1": ShellTube(1), "shell2": ShellTube(2),
		"unmixed": CrossflowUnmixed(), "cmax": CrossflowCmaxMixed(), "cmin": CrossflowCminMixed(), "both": CrossflowBothMixed(),
	}
	var out []shellPair
	for _, k := range []string{"parallel", "shell1", "shell2", "unmixed", "cmax", "cmin"} {
		a := arrs[k]
		for _, x := range [][2]float64{{0.3, 0.5}, {0.2, 1.5}} {
			out = append(out, shellPair{
				"CorrectionFactor/" + k, x,
				func(p, r float64) (float64, error) { return CorrectionFactor(a, p, r) },
				func(v, s []float64, c [][]float64) (Result[float64], error) {
					return CorrectionFactorPropagate(a, v, s, c)
				},
				func(p, r Measured[float64]) (Result[float64], error) { return CorrectionFactorU(a, p, r) },
			})
		}
	}
	for _, k := range []string{"counterflow", "parallel", "shell1", "shell2", "unmixed", "cmax", "cmin", "both"} {
		a := arrs[k]
		out = append(out, shellPair{
			"Effectiveness/" + k,
			[2]float64{2, 0.5},
			func(n, c float64) (float64, error) { return Effectiveness(a, n, c) },
			func(v, s []float64, c [][]float64) (Result[float64], error) {
				return EffectivenessPropagate(a, v, s, c)
			},
			func(n, c Measured[float64]) (Result[float64], error) { return EffectivenessU(a, n, c) },
		})
		if k == "both" {
			continue
		}
		out = append(out, shellPair{
			"Ntu/" + k,
			[2]float64{0.5, 0.5},
			func(e, c float64) (float64, error) { return Ntu(a, e, c) },
			func(v, s []float64, c [][]float64) (Result[float64], error) { return NtuPropagate(a, v, s, c) },
			func(e, c Measured[float64]) (Result[float64], error) { return NtuU(a, e, c) },
		})
	}
	return out
}

func shellDiff(f func(x float64) (float64, error), x float64) (float64, error) {
	h := 1e-6 * math.Max(math.Abs(x), 1)
	a, err := f(x + h)
	if err != nil {
		return 0, err
	}
	b, err := f(x - h)
	if err != nil {
		return 0, err
	}
	return (a - b) / (2 * h), nil
}

func closeTo(got, want float64) bool { return math.Abs(got-want) <= 1e-5*(1+math.Abs(want)) }

// Each gradient is checked against a central difference of the plain call, and
// the U form is called with the same inputs.
func TestShellPairGradients(t *testing.T) {
	for _, c := range shellPairs() {
		t.Run(c.name, func(t *testing.T) {
			res, err := c.prop(c.x[:], []float64{0.01, 0.01}, nil)
			if err != nil {
				t.Fatal(err)
			}
			for i := 0; i < 2; i++ {
				fd, ferr := shellDiff(func(x float64) (float64, error) {
					w := c.x
					w[i] = x
					return c.plain(w[0], w[1])
				}, c.x[i])
				if ferr != nil {
					t.Fatal(ferr)
				}
				if !closeTo(res.Gradient[i], fd) {
					t.Errorf("gradient %d got %v want %v", i, res.Gradient[i], fd)
				}
			}
			u, err := c.u(Measured[float64]{c.x[0], 0.01}, Measured[float64]{c.x[1], 0.01})
			if err != nil {
				t.Fatal(err)
			}
			if u.Gradient != nil || u.StdDev != res.StdDev {
				t.Errorf("U form differs: %v vs %v", u, res)
			}
			want, werr := c.plain(c.x[0], c.x[1])
			if werr != nil {
				t.Fatal(werr)
			}
			if math.Float64bits(u.Value) != math.Float64bits(want) {
				t.Errorf("value %v is not the plain value %v", u.Value, want)
			}
		})
	}
}

// Exact inputs have no spread; a correlation matrix of linked inputs gives the
// spread of the linear combination of the two standard deviations.
func TestShellPairExactAndLinked(t *testing.T) {
	for _, c := range shellPairs() {
		t.Run(c.name, func(t *testing.T) {
			r, err := c.u(Exact(c.x[0]), Exact(c.x[1]))
			if err != nil || r.StdDev != 0 {
				t.Fatalf("exact inputs: %v %v", r, err)
			}
			u := []float64{0.01, 0.02}
			ind, err := c.prop(c.x[:], u, nil)
			if err != nil {
				t.Fatal(err)
			}
			linked, err := c.prop(c.x[:], u, [][]float64{{1, 1}, {1, 1}})
			if err != nil {
				t.Fatal(err)
			}
			want := math.Abs(ind.Gradient[0]*u[0] + ind.Gradient[1]*u[1])
			if math.Abs(linked.StdDev-want) > 1e-12*(1+want) {
				t.Errorf("linked sd %v want %v", linked.StdDev, want)
			}
			if _, err := c.prop(c.x[:], u, [][]float64{{1, 0.5}, {0.4, 1}}); !errors.Is(err, ErrBadCorrelation) {
				t.Errorf("bad matrix: %v", err)
			}
			if _, err := c.prop(c.x[:], []float64{-1, 0}, nil); !errors.Is(err, ErrBadStdDev) {
				t.Errorf("bad std_dev: %v", err)
			}
		})
	}
}

// Errors of the plain call come back unchanged.
func TestShellPairPlainErrors(t *testing.T) {
	_, perr := ShellTubeEffectiveness(-1.0, 0.5, 2)
	_, err := ShellTubeEffectivenessU(Measured[float64]{-1, 0.1}, Measured[float64]{0.5, 0.1}, 2)
	if perr == nil || err == nil || err.Error() != perr.Error() {
		t.Fatalf("got %v want %v", err, perr)
	}
	_, perr = Ntu(CrossflowBothMixed(), 0.5, 0.5)
	if _, err = NtuU(CrossflowBothMixed(), Exact(0.5), Exact(0.5)); err == nil || err.Error() != perr.Error() {
		t.Fatalf("got %v want %v", err, perr)
	}
	if _, err = ShellTubeNtuU(Exact(0.95), Exact(0.5), 1); err == nil {
		t.Fatal("effectiveness above the arrangement limit is an error")
	}
	if _, err = SeriesParallelEffectivenessU(Exact(0.9), Exact(0.5), 2); err == nil {
		t.Fatal("above 1/(1+cr) is an error")
	}
}

// Input limits and the end of a range.
func TestShellLimits(t *testing.T) {
	r, err := ShellTubeEffectivenessU(Measured[float64]{2, 0.01}, Measured[float64]{0.99, 0.02}, 2)
	if err != nil || r.Warning != "near_limit: cr" {
		t.Errorf("cr: %v %v", r, err)
	}
	r, err = ShellTubeEffectivenessU(Measured[float64]{0.01, 0.02}, Measured[float64]{0.5, 0}, 2)
	if err != nil || r.Warning != "near_limit: ntu" {
		t.Errorf("ntu: %v %v", r, err)
	}
	r, err = SeriesParallelEffectivenessU(Measured[float64]{0.65, 0.02}, Measured[float64]{0.5, 0}, 2)
	if err != nil || r.Warning != "near_limit: unit_effectiveness" {
		t.Errorf("unit_effectiveness: %v %v", r, err)
	}
	r, err = ShellTubeNtuU(Measured[float64]{0.5, 0.01}, Measured[float64]{0.5, 0.01}, 2)
	if err != nil || r.Warning != "" {
		t.Errorf("inside the range: %v %v", r, err)
	}
	// The inverse has an infinite slope at the end of the range below cr = 1.
	if _, err = SeriesCounterflowUnitEffectivenessU(Measured[float64]{1, 0.01}, Measured[float64]{0.5, 0.01}, 2); !errors.Is(err, ErrUnavailable) {
		t.Errorf("end of range: %v", err)
	}
	g := seriesCounterflowGrad(false, 1, 1, 4)
	if g[0] != 0.25 || g[1] != 0 {
		t.Errorf("slope at the end of the range: %v", g)
	}
	// The branch cr = 1 is continuous with its neighbor.
	a, aerr := SeriesCounterflowEffectivenessPropagate([]float64{0.4, 1}, []float64{0, 0}, nil, 3)
	b, berr := SeriesCounterflowEffectivenessPropagate([]float64{0.4, 1 - 1e-7}, []float64{0, 0}, nil, 3)
	if aerr != nil || berr != nil {
		t.Fatal(aerr, berr)
	}
	for i := range a.Gradient {
		if !closeTo(a.Gradient[i], b.Gradient[i]) {
			t.Errorf("gradient %d jumps at cr = 1: %v %v", i, a.Gradient[i], b.Gradient[i])
		}
	}
}

func TestShellTubeMaxP(t *testing.T) {
	for _, n := range []uint32{1, 2, 4} {
		for _, r := range []float64{0.5, 1, 2} {
			res, err := ShellTubeMaxPPropagate([]float64{r}, []float64{0.01}, nil, n)
			if err != nil {
				t.Fatal(err)
			}
			fd, err := shellDiff(func(x float64) (float64, error) { return ShellTubeMaxP(x, n) }, r)
			if err != nil {
				t.Fatal(err)
			}
			if !closeTo(res.Gradient[0], fd) {
				t.Errorf("n=%d r=%v got %v want %v", n, r, res.Gradient[0], fd)
			}
		}
	}
	u, err := ShellTubeMaxPU(Exact(1.0), 2)
	if err != nil || u.StdDev != 0 {
		t.Errorf("exact: %v %v", u, err)
	}
	if _, err = ShellTubeMaxPU(Exact(-1.0), 2); err == nil {
		t.Error("negative r is an error")
	}
	if _, err = ShellTubeMaxPPropagate([]float64{1, 2}, []float64{0, 0}, nil, 2); err == nil {
		t.Error("wrong length is an error")
	}
	r, err := ShellTubeMaxPU(Measured[float64]{0.01, 0.02}, 2)
	if err != nil || r.Warning != "near_limit: r" {
		t.Errorf("limit: %v %v", r, err)
	}
	c, err := ShellTubeMaxPPropagate([]float64{1}, []float64{0.1}, [][]float64{{1}}, 2)
	if err != nil || c.StdDev <= 0 {
		t.Errorf("one input with a matrix: %v %v", c, err)
	}
}

var rateInputs = []float64{100, 20, 2, 3, 4}

func rateArrangements() map[string]Arrangement {
	return map[string]Arrangement{
		"counterflow": Counterflow(), "parallel": ParallelFlow(), "shell2": ShellTube(2), "crossflow_unmixed": CrossflowUnmixed(),
		"cmax": CrossflowCmaxMixed(), "both": CrossflowBothMixed(),
	}
}

func TestRateGradients(t *testing.T) {
	for name, a := range rateArrangements() {
		t.Run(name, func(t *testing.T) {
			for _, v := range [][]float64{rateInputs, {100, 20, 5, 3, 4}} {
				res, err := RatePropagate(a, v, []float64{0.5, 0.5, 0.1, 0.1, 0.1}, nil)
				if err != nil {
					t.Fatal(err)
				}
				for o := 0; o < 3; o++ {
					for i := range v {
						fd, derr := shellDiff(func(x float64) (float64, error) {
							w := append([]float64(nil), v...)
							w[i] = x
							r, rerr := Rate(a, w[0], w[1], w[2], w[3], w[4])
							return [3]float64{r.Duty, r.THotOut, r.TColdOut}[o], rerr
						}, v[i])
						if derr != nil {
							t.Fatal(derr)
						}
						if !closeTo(res[o].Gradient[i], fd) {
							t.Errorf("%v output %d input %d got %v want %v", v, o, i, res[o].Gradient[i], fd)
						}
					}
				}
				ru, err := RateU(a, Measured[float64]{v[0], 0.5}, Measured[float64]{v[1], 0.5}, Measured[float64]{v[2], 0.1},
					Measured[float64]{v[3], 0.1}, Measured[float64]{v[4], 0.1})
				if err != nil || ru[0].StdDev != res[0].StdDev || ru[1].Gradient != nil {
					t.Errorf("U form: %v %v", ru, err)
				}
			}
		})
	}
}

func TestSizeUaGradients(t *testing.T) {
	for name, a := range rateArrangements() {
		if name == "both" {
			continue
		}
		t.Run(name, func(t *testing.T) {
			v := []float64{100, 20, 2, 3, 80}
			res, err := SizeUaPropagate(a, v, []float64{0.5, 0.5, 0.1, 0.1, 1}, nil)
			if err != nil {
				t.Fatal(err)
			}
			for i := range v {
				fd, err := shellDiff(func(x float64) (float64, error) {
					w := append([]float64(nil), v...)
					w[i] = x
					return SizeUa(a, w[0], w[1], w[2], w[3], w[4])
				}, v[i])
				if err != nil {
					t.Fatal(err)
				}
				if !closeTo(res.Gradient[i], fd) {
					t.Errorf("input %d got %v want %v", i, res.Gradient[i], fd)
				}
			}
			if u, err := SizeUaU(a, Exact(v[0]), Exact(v[1]), Exact(v[2]), Exact(v[3]), Exact(v[4])); err != nil || u.StdDev != 0 {
				t.Errorf("exact: %v %v", u, err)
			}
		})
	}
	if _, err := SizeUaU(CrossflowBothMixed(), Exact(100.0), Exact(20.0), Exact(2.0), Exact(3.0), Exact(80.0)); err == nil {
		t.Error("both-mixed has no inverse")
	}
}

// At c_hot = c_cold the smaller capacity rate changes: the result has the larger
// spread of the two sides and the near_limit warning.
func TestRateSeam(t *testing.T) {
	m := func(v, s float64) Measured[float64] { return Measured[float64]{v, s} }
	a := Counterflow()
	r, err := RateU(a, m(100, 0.5), m(20, 0.5), m(2.5, 0.1), m(2.5, 0.1), m(4, 0.1))
	if err != nil {
		t.Fatal(err)
	}
	if r[0].Warning != "near_limit: c_hot" {
		t.Errorf("warning %q", r[0].Warning)
	}
	for _, hot := range []float64{2.4, 2.6} {
		side, serr := RateU(a, m(100, 0.5), m(20, 0.5), m(hot, 0.1), m(2.5, 0.1), m(4, 0.1))
		if serr != nil {
			t.Fatal(serr)
		}
		if side[0].Warning != "near_limit: c_hot" {
			t.Errorf("c_hot %v warning %q", hot, side[0].Warning)
		}
	}
	far, err := RateU(a, m(100, 0.5), m(20, 0.5), m(2, 0.1), m(3, 0.1), m(4, 0.1))
	if err != nil || far[0].Warning != "" {
		t.Errorf("away from the seam: %v %v", far, err)
	}
	exact, err := RateU(a, m(100, 0.5), m(20, 0.5), m(2.5, 0), m(2.5, 0), m(4, 0.1))
	if err != nil || exact[0].Warning != "" {
		t.Errorf("exact capacities: %v %v", exact, err)
	}
	s, err := SizeUaU(a, m(100, 0.5), m(20, 0.5), m(2.5, 0.1), m(2.5, 0.1), m(80, 1))
	if err != nil || s.Warning != "near_limit: c_hot" {
		t.Errorf("size_ua: %v %v", s, err)
	}
	if _, err = RateU(a, m(10, 0.5), m(20, 0.5), m(2.5, 0.1), m(2.5, 0.1), m(4, 0.1)); err == nil {
		t.Error("cold inlet above hot inlet is an error")
	}
	// the same inlets with a positive duty has no value
	if _, err = SizeUaU(a, Exact(20.0), Exact(20.0), Exact(2.0), Exact(3.0), Exact(1.0)); err == nil {
		t.Error("equal inlets with a duty is an error")
	}
	// equal inlets with no duty: the slope to the inlets is not finite
	if _, err = SizeUaU(a, m(20, 1), m(20, 1), Exact(2.0), Exact(3.0), Exact(0.0)); !errors.Is(err, ErrUnavailable) {
		t.Errorf("equal inlets: %v", err)
	}
	if _, err = RatePropagate(a, []float64{1, 2}, []float64{0, 0}, nil); err == nil {
		t.Error("wrong length is an error")
	}
}

// replayShell replays the rows of the reference table of these functions.
var shellReplayed = map[string]bool{
	"shell_tube_effectiveness": true, "shell_tube_ntu": true, "series_counterflow_effectiveness": true,
	"series_counterflow_unit_effectiveness": true, "series_parallel_effectiveness": true,
	"series_parallel_unit_effectiveness": true, "rate": true, "size_ua": true,
}

// withoutReplayed drops the table functions that TestShellReference replays.
func withoutReplayed(names []string) []string {
	var out []string
	for _, n := range names {
		if !shellReplayed[n] {
			out = append(out, n)
		}
	}
	return out
}

// shellReplayGradient runs the Propagate form that a row of the table names.
func shellReplayGradient(key []string, x, s []float64) ([]float64, error) {
	switch key[1] {
	case "rate":
		res, err := RatePropagate(rateArrangements()[key[2]], x, s, nil)
		o := map[string]int{"duty": 0, "t_hot_out": 1, "t_cold_out": 2}[key[3]]
		return res[o].Gradient, err
	case "size_ua":
		res, err := SizeUaPropagate(rateArrangements()[key[2]], x, s, nil)
		return res.Gradient, err
	}
	k, err := strconv.ParseUint(key[2], 10, 32)
	if err != nil {
		return nil, err
	}
	fn := map[string]func([]float64, []float64, [][]float64, uint32) (Result[float64], error){
		"shell_tube_effectiveness":              ShellTubeEffectivenessPropagate[float64],
		"shell_tube_ntu":                        ShellTubeNtuPropagate[float64],
		"series_counterflow_effectiveness":      SeriesCounterflowEffectivenessPropagate[float64],
		"series_counterflow_unit_effectiveness": SeriesCounterflowUnitEffectivenessPropagate[float64],
		"series_parallel_effectiveness":         SeriesParallelEffectivenessPropagate[float64],
		"series_parallel_unit_effectiveness":    SeriesParallelUnitEffectivenessPropagate[float64],
	}[key[1]]
	res, err := fn(x, s, nil, uint32(k))
	return res.Gradient, err
}

func TestShellReference(t *testing.T) {
	data, err := os.ReadFile(referenceTable)
	if err != nil {
		if data, err = os.ReadFile(referenceCopy); err != nil {
			t.Fatal(err)
		}
	}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		f := strings.Split(line, "\t")
		if len(f) < 3 || !strings.HasPrefix(f[0], "p3:") {
			continue
		}
		key := strings.Split(f[0], ":")
		if !shellReplayed[key[1]] {
			continue
		}
		x, w := parseFloats(t, f[1]), parseFloats(t, f[2])
		want := w[len(w)-len(x):]
		s := make([]float64, len(x))
		got, err := shellReplayGradient(key, x, s)
		if err != nil {
			t.Fatalf("%s %v: %v", f[0], x, err)
		}
		for i := range x {
			if math.Abs(got[i]-want[i]) > referenceTol*math.Max(math.Abs(want[i]), 1e-12) {
				t.Errorf("%s %v: gradient %d got %v want %v", f[0], x, i, got[i], want[i])
			}
		}
		rows++
	}
	if rows < 40 {
		t.Fatalf("only %d rows replayed", rows)
	}
}
