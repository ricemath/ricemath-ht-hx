package hthx

import "math"

// Uncertain forms of the flow NTU, the end-difference mean and the temperature
// functions. They use the types, the propagation and the seam core of
// uncertain.go and uncertain_seam.go.

var (
	limEff  = limit{"effectiveness", 0, 1}
	limDuty = limit{"duty", 0, math.Inf(1)}
)

func tempLimits(names ...string) []limit {
	out := make([]limit, len(names))
	for i, n := range names {
		out[i] = limit{n, math.Inf(-1), math.Inf(1)}
	}
	return out
}

func (a dual) sub(b dual) dual { return a.zip(b, a.v-b.v, 1, -1) }

// compose gives a function value v of x and y with the partial derivatives g.
func compose(v float64, g [2]float64, x, y dual) dual { return x.zip(y, v, g[0], g[1]) }

// check is a linear test: coef . values + offset is within 2 standard
// deviations of 0 (a seam) or its lower side leaves 0 (a limit).
type check struct {
	coef   []float64
	offset float64
	name   string
	seam   bool
}

// applyChecks sets the near_limit warning of res from the checks, when it has none.
func applyChecks[T Float](res *Result[T], v, s []T, corr [][]T, checks []check) {
	if res.Warning != "" {
		return
	}
	for _, c := range checks {
		x := c.offset
		for i, ci := range c.coef {
			x += ci * float64(v[i])
		}
		variance := 0.0
		for i, ci := range c.coef {
			for j, cj := range c.coef {
				rij := 0.0
				switch {
				case corr != nil:
					rij = float64(corr[i][j])
				case i == j:
					rij = 1
				}
				variance += ci * cj * float64(s[i]) * float64(s[j]) * rij
			}
		}
		sd := 0.0
		if variance > 0 {
			sd = math.Sqrt(variance)
		}
		hit := x-2*sd < 0
		if c.seam {
			hit = math.Abs(x) <= 2*sd
		}
		if sd > 0 && hit {
			res.Warning = "near_limit: " + c.name
			return
		}
	}
}

// ---------------------------------------------------------------------------
// NTU functions of the flow arrangements.

// counterflowNtuGrad gives the NTU and its gradient (effectiveness, cr). At
// cr >= 1 the plain call returns w; the slope there is that of the limit
// w - w^2 d / 2 with d = 1 - cr.
func counterflowNtuGrad(e, cr float64) (ntu float64, grad [2]float64) {
	w := e / (1 - e)
	dwde := 1 / ((1 - e) * (1 - e))
	d := 1 - cr
	if cr >= 1 {
		return w, [2]float64{(1 - w*d) * dwde, w * w / 2}
	}
	x := w * d
	var n, dnw, dnd float64
	if math.Abs(x) < 1e-3 {
		n = w * (1 - x/2 + x*x/3 - x*x*x/4 + x*x*x*x/5)
		dnw = 1 - x + x*x - x*x*x + x*x*x*x
		dnd = w * w * (-0.5 + 2*x/3 - 3*x*x/4 + 4*x*x*x/5)
	} else {
		l := math.Log1p(x)
		n = l / d
		dnw = 1 / (1 + x)
		dnd = w/((1+x)*d) - l/(d*d)
	}
	return n, [2]float64{dnw * dwde, -dnd}
}

func parallelNtuGrad(e, cr float64) (ntu float64, grad [2]float64) {
	s := 1 + cr
	u := e * s
	n := -math.Log1p(-u) / s
	return n, [2]float64{1 / (1 - u), e/(s*(1-u)) - n/s}
}

// CounterflowNtuPropagate is the slice form of CounterflowNtu (effectiveness, cr).
func CounterflowNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return CounterflowNtu(values[0], values[1]) },
		func(v []float64) ([]float64, error) {
			_, g := counterflowNtuGrad(v[0], v[1])
			return g[:], nil
		}, values, stdDevs, corr, []limit{limEff, limCr}, true)
}

// CounterflowNtuU takes one Measured for each input of CounterflowNtu.
func CounterflowNtuU[T Float](effectiveness, cr Measured[T]) (Result[T], error) {
	v, s := splitMeasured(effectiveness, cr)
	return propagateU(CounterflowNtuPropagate(v, s, nil))
}

// ParallelFlowNtuPropagate is the slice form of ParallelFlowNtu (effectiveness, cr).
func ParallelFlowNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return ParallelFlowNtu(values[0], values[1]) },
		func(v []float64) ([]float64, error) {
			_, g := parallelNtuGrad(v[0], v[1])
			return g[:], nil
		}, values, stdDevs, corr, []limit{limEff, limCr}, true)
}

// ParallelFlowNtuU takes one Measured for each input of ParallelFlowNtu.
func ParallelFlowNtuU[T Float](effectiveness, cr Measured[T]) (Result[T], error) {
	v, s := splitMeasured(effectiveness, cr)
	return propagateU(ParallelFlowNtuPropagate(v, s, nil))
}

// PhaseChangeNtuPropagate is the slice form of PhaseChangeNtu (effectiveness).
func PhaseChangeNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 1); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return PhaseChangeNtu(values[0]) },
		func(v []float64) ([]float64, error) { return []float64{1 / (1 - v[0])}, nil },
		values, stdDevs, corr, []limit{limEff}, true)
}

// PhaseChangeNtuU takes one Measured for the input of PhaseChangeNtu.
func PhaseChangeNtuU[T Float](effectiveness Measured[T]) (Result[T], error) {
	v, s := splitMeasured(effectiveness)
	return propagateU(PhaseChangeNtuPropagate(v, s, nil))
}

// ---------------------------------------------------------------------------
// Four-temperature functions.

func lmtd4Grad(parallel bool, v []float64) []float64 {
	if parallel {
		g := logMeanGradOf(v[0]-v[2], v[1]-v[3])
		return []float64{g[0], g[1], -g[0], -g[1]}
	}
	g := logMeanGradOf(v[0]-v[3], v[1]-v[2])
	return []float64{g[0], g[1], -g[1], -g[0]}
}

func logMeanGradOf(a, b float64) []float64 { _, g := logMeanGrad(a, b); return g }

func endChecks(parallel bool) []check {
	if parallel {
		return []check{
			{[]float64{1, -1, -1, 1}, 0, "t_hot_in", true},
			{[]float64{1, 0, -1, 0}, 0, "t_hot_in", false},
			{[]float64{0, 1, 0, -1}, 0, "t_hot_out", false},
		}
	}
	return []check{
		{[]float64{1, -1, 1, -1}, 0, "t_hot_in", true},
		{[]float64{1, 0, 0, -1}, 0, "t_hot_in", false},
		{[]float64{0, 1, -1, 0}, 0, "t_hot_out", false},
	}
}

var hxTemps = []string{"t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"}

func lmtd4Propagate[T Float](plain func(a, b, c, d T) (T, error), parallel bool, values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 4); err != nil {
		return Result[T]{Err: err}, err
	}
	r, err := propagate(func() (T, error) { return plain(values[0], values[1], values[2], values[3]) },
		func(v []float64) ([]float64, error) { return lmtd4Grad(parallel, v), nil },
		values, stdDevs, corr, tempLimits(hxTemps...), true)
	if err == nil {
		applyChecks(&r, values, stdDevs, corr, endChecks(parallel))
	}
	return r, err
}

// CounterflowLmtdPropagate is the slice form of CounterflowLmtd
// (tHotIn, tHotOut, tColdIn, tColdOut).
func CounterflowLmtdPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return lmtd4Propagate(CounterflowLmtd[T], false, values, stdDevs, corr)
}

// CounterflowLmtdU takes one Measured for each input of CounterflowLmtd.
func CounterflowLmtdU[T Float](tHotIn, tHotOut, tColdIn, tColdOut Measured[T]) (Result[T], error) {
	v, s := splitMeasured(tHotIn, tHotOut, tColdIn, tColdOut)
	return propagateU(CounterflowLmtdPropagate(v, s, nil))
}

// ParallelFlowLmtdPropagate is the slice form of ParallelFlowLmtd.
func ParallelFlowLmtdPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return lmtd4Propagate(ParallelFlowLmtd[T], true, values, stdDevs, corr)
}

// ParallelFlowLmtdU takes one Measured for each input of ParallelFlowLmtd.
func ParallelFlowLmtdU[T Float](tHotIn, tHotOut, tColdIn, tColdOut Measured[T]) (Result[T], error) {
	v, s := splitMeasured(tHotIn, tHotOut, tColdIn, tColdOut)
	return propagateU(ParallelFlowLmtdPropagate(v, s, nil))
}

// prGrads gives P, R and their gradients for (tIn, tOut, tOtherIn, tOtherOut).
func prGrads(v []float64) (p, r float64, gp, gr []float64) {
	change, inlet, other := v[1]-v[0], v[2]-v[0], v[2]-v[3]
	p, r = change/inlet, other/change
	gp = []float64{(change - inlet) / (inlet * inlet), 1 / inlet, -change / (inlet * inlet), 0}
	gr = []float64{other / (change * change), -other / (change * change), 1 / change, -1 / change}
	return
}

// PAndRPropagate is the slice form of PAndR (tIn, tOut, tOtherIn, tOtherOut). It
// gives one Result for P and one for R.
func PAndRPropagate[T Float](values, stdDevs []T, corr [][]T) ([2]Result[T], error) {
	var out [2]Result[T]
	if err := checkLen(values, stdDevs, 4); err != nil {
		out[0], out[1] = Result[T]{Err: err}, Result[T]{Err: err}
		return out, err
	}
	names := tempLimits("t_in", "t_out", "t_other_in", "t_other_out")
	for k := 0; k < 2; k++ {
		r, err := propagate(func() (T, error) {
			pr, e := PAndR(values[0], values[1], values[2], values[3])
			return pr[k], e
		}, func(v []float64) ([]float64, error) {
			_, _, gp, gr := prGrads(v)
			if k == 0 {
				return gp, nil
			}
			return gr, nil
		}, values, stdDevs, corr, names, true)
		if err != nil {
			return [2]Result[T]{}, err
		}
		x, sd := float64(r.Value), float64(r.StdDev)
		leaves := x-2*sd < 0
		if k == 0 {
			leaves = leaves || x+2*sd > 1
		}
		if sd > 0 && leaves {
			r.Warning = "near_limit: " + [2]string{"p", "r"}[k]
		}
		out[k] = r
	}
	return out, nil
}

// PAndRU takes one Measured for each input of PAndR and gives P and R.
func PAndRU[T Float](tIn, tOut, tOtherIn, tOtherOut Measured[T]) ([2]Result[T], error) {
	v, s := splitMeasured(tIn, tOut, tOtherIn, tOtherOut)
	out, err := PAndRPropagate(v, s, nil)
	for i := range out {
		out[i].Gradient = nil
	}
	return out, err
}

// ---------------------------------------------------------------------------
// Mean temperature difference and UA.

// correctionFactorGradient is the gradient of CorrectionFactor (p, r).
// Counterflow has F = 1 and parallel flow has the exact closed form (the ratio
// of the counterflow and the parallel NTU). The other arrangements have no
// closed form here: their gradient is a Richardson-extrapolated central
// difference of the plain call.
func correctionFactorGradient(a Arrangement, v [2]float64) ([2]float64, error) {
	if a.Kind == ArrangementCounterflow || v[0] <= 0 {
		if _, err := CorrectionFactor(a, v[0], v[1]); err != nil {
			return [2]float64{}, err
		}
		return [2]float64{}, nil
	}
	if a.Kind == ArrangementParallelFlow {
		e, cr, de, dcr := v[0], v[1], [2]float64{1, 0}, [2]float64{0, 1}
		if v[1] > 1 {
			e, cr = v[0]*v[1], 1/v[1]
			de, dcr = [2]float64{v[1], v[0]}, [2]float64{0, -1 / (v[1] * v[1])}
		}
		nc, gc := counterflowNtuGrad(e, cr)
		na, ga := parallelNtuGrad(e, cr)
		var g [2]float64
		for i := range g {
			dc := gc[0]*de[i] + gc[1]*dcr[i]
			da := ga[0]*de[i] + ga[1]*dcr[i]
			g[i] = (dc*na - nc*da) / (na * na)
		}
		return g, nil
	}
	var g [2]float64
	for i := 0; i < 2; i++ {
		f := func(x float64) (float64, error) {
			w := v
			w[i] = x
			return CorrectionFactor(a, w[0], w[1])
		}
		d, err := richardson(f, v[i])
		if err != nil {
			return g, err
		}
		g[i] = d
	}
	return g, nil
}

// richardson is the derivative at x from central differences with steps h and
// h/2, falling back to one-sided differences at an edge of the range.
func richardson(f func(float64) (float64, error), x float64) (float64, error) {
	h := 1e-3 * math.Max(math.Abs(x), 1e-2)
	eval := func(k float64) (float64, error) { return f(x + k*h) }
	try := func(ks []float64, w []float64, den float64) (float64, bool) {
		s := 0.0
		for i, k := range ks {
			y, err := eval(k)
			if err != nil {
				return 0, false
			}
			s += w[i] * y
		}
		return s / (den * h), true
	}
	if d, ok := try([]float64{-2, -1, 1, 2}, []float64{1, -8, 8, -1}, 12); ok {
		return d, nil
	}
	if d, ok := try([]float64{0, 1, 2}, []float64{-3, 4, -1}, 2); ok {
		return d, nil
	}
	if d, ok := try([]float64{0, -1, -2}, []float64{3, -4, 1}, -2); ok {
		return d, nil
	}
	_, err := f(x)
	if err == nil {
		err = &UnavailableError{Reason: "correction factor derivative"}
	}
	return math.NaN(), err
}

// mtdGrad gives the mean temperature difference and its gradient.
func mtdGrad(a Arrangement, v []float64) (mtd float64, grad []float64, err error) {
	m, err := MeanTemperatureDifference(a, v[0], v[1], v[2], v[3])
	if err != nil {
		return 0, nil, err
	}
	l, err := CounterflowLmtd(v[0], v[1], v[2], v[3])
	if err != nil {
		return 0, nil, err
	}
	p, r, gp, gr := prGrads([]float64{v[2], v[3], v[0], v[1]})
	fg, err := correctionFactorGradient(a, [2]float64{p, r})
	if err != nil {
		return 0, nil, err
	}
	f := m / l
	gl := lmtd4Grad(false, v)
	mp := func(g []float64) []float64 { return []float64{g[2], g[3], g[0], g[1]} }
	gp, gr = mp(gp), mp(gr)
	out := make([]float64, 4)
	for k := range out {
		out[k] = f*gl[k] + l*(fg[0]*gp[k]+fg[1]*gr[k])
	}
	return m, out, nil
}

// MeanTemperatureDifferencePropagate is the slice form of
// MeanTemperatureDifference (tHotIn, tHotOut, tColdIn, tColdOut); the
// arrangement stays an exact argument.
func MeanTemperatureDifferencePropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 4); err != nil {
		return Result[T]{Err: err}, err
	}
	r, err := propagate(func() (T, error) {
		return MeanTemperatureDifference(arrangement, values[0], values[1], values[2], values[3])
	}, func(v []float64) ([]float64, error) {
		_, g, e := mtdGrad(arrangement, v)
		return g, e
	}, values, stdDevs, corr, tempLimits(hxTemps...), true)
	if err == nil {
		applyChecks(&r, values, stdDevs, corr, endChecks(false))
	}
	return r, err
}

// MeanTemperatureDifferenceU takes one Measured for each real input.
func MeanTemperatureDifferenceU[T Float](arrangement Arrangement, tHotIn, tHotOut, tColdIn, tColdOut Measured[T]) (Result[T], error) {
	v, s := splitMeasured(tHotIn, tHotOut, tColdIn, tColdOut)
	return propagateU(MeanTemperatureDifferencePropagate(arrangement, v, s, nil))
}

// UaFromTemperaturesPropagate is the slice form of UaFromTemperatures
// (tHotIn, tHotOut, tColdIn, tColdOut, duty).
func UaFromTemperaturesPropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 5); err != nil {
		return Result[T]{Err: err}, err
	}
	r, err := propagate(func() (T, error) {
		return UaFromTemperatures(arrangement, values[0], values[1], values[2], values[3], values[4])
	}, func(v []float64) ([]float64, error) {
		m, g, e := mtdGrad(arrangement, v[:4])
		if e != nil {
			return nil, e
		}
		k := -v[4] / (m * m)
		return []float64{g[0] * k, g[1] * k, g[2] * k, g[3] * k, 1 / m}, nil
	}, values, stdDevs, corr, append(tempLimits(hxTemps...), limDuty), true)
	if err == nil {
		checks := endChecks(false)
		for i := range checks {
			checks[i].coef = append(checks[i].coef, 0)
		}
		applyChecks(&r, values, stdDevs, corr, checks)
	}
	return r, err
}

// UaFromTemperaturesU takes one Measured for each real input.
func UaFromTemperaturesU[T Float](arrangement Arrangement, tHotIn, tHotOut, tColdIn, tColdOut, duty Measured[T]) (Result[T], error) {
	v, s := splitMeasured(tHotIn, tHotOut, tColdIn, tColdOut, duty)
	return propagateU(UaFromTemperaturesPropagate(arrangement, v, s, nil))
}

// ---------------------------------------------------------------------------
// Temperature profiles.

func phiDual(s dual) dual {
	x := s.v
	if math.Abs(x) < 1e-3 {
		v := 1 - x/2 + x*x/6 - x*x*x/24
		return s.chain(v, -0.5+x/3-x*x/8)
	}
	return s.neg().expM1().neg().div(s)
}

// rateDual gives duty, hot outlet and cold outlet of a counterflow rating.
func rateDual(v []dual, hotMin bool) (duty, tho, tco dual) {
	thi, tci, ch, cc, ua := v[0], v[1], v[2], v[3], v[4]
	cmin, cmax := cc, ch
	if hotMin {
		cmin, cmax = ch, cc
	}
	cr := cmin.div(cmax)
	x := ua.div(cmin)
	crv := math.Min(cr.v, 1)
	_, g := counterflowEffectivenessGrad(x.v, crv)
	e := compose(counterflowEffValue(x.v, crv), [2]float64{g[0], g[1]}, x, cr)
	dt := thi.sub(tci)
	duty = e.mul(cmin).mul(dt)
	tho = thi.sub(e.mul(cmin.div(ch)).mul(dt))
	tco = tci.add(e.mul(cmin.div(cc)).mul(dt))
	return
}

func counterflowEffValue(ntu, cr float64) float64 {
	v, _ := counterflowEffectivenessGrad(ntu, cr)
	return v
}

func profileDual(parallel bool, v []float64, hotMin bool) [2]dual {
	x := seed(v)
	thi, tci, ch, cc, ua, z := x[0], x[1], x[2], x[3], x[4], x[5]
	one := dualConst(1, 6)
	if parallel {
		b := ua.mul(one.div(ch).add(one.div(cc)))
		q := thi.sub(tci).mul(ua).mul(z).mul(phiDual(b.mul(z)))
		return [2]dual{thi.sub(q.div(ch)), tci.add(q.div(cc))}
	}
	_, tho, tco := rateDual(x[:5], hotMin)
	a := ua.mul(one.div(ch).sub(one.div(cc)))
	if a.v >= 0 {
		q := thi.sub(tco).mul(ua).mul(z).mul(phiDual(a.mul(z)))
		return [2]dual{thi.sub(q.div(ch)), tco.sub(q.div(cc))}
	}
	w := one.sub(z)
	q := tho.sub(tci).mul(ua).mul(w).mul(phiDual(a.neg().mul(w)))
	return [2]dual{tho.add(q.div(ch)), tci.add(q.div(cc))}
}

func profilePropagate[T Float](plain func(a, b, c, d, e, f T) ([2]T, error), parallel bool, values, stdDevs []T, corr [][]T) ([2]Result[T], error) {
	var out [2]Result[T]
	if err := checkLen(values, stdDevs, 6); err != nil {
		out[0], out[1] = Result[T]{Err: err}, Result[T]{Err: err}
		return out, err
	}
	v := make([]float64, 6)
	for i := range v {
		v[i] = float64(values[i])
	}
	limits := []limit{
		{"t_hot_in", v[1], math.Inf(1)},
		{"t_cold_in", math.Inf(-1), v[0]},
		{"c_hot", 0, math.Inf(1)},
		{"c_cold", 0, math.Inf(1)},
		{"ua", 0, math.Inf(1)},
		{"z", 0, 1},
	}
	m := seamModel{eval: func(x []float64, sides []int) ([]float64, [][]float64, error) {
		hotMin := true
		if len(sides) > 0 {
			hotMin = sides[0] == 0
		}
		o := profileDual(parallel, x, hotMin)
		return []float64{o[0].v, o[1].v}, [][]float64{o[0].d, o[1].d}, nil
	}}
	if !parallel {
		m.seams = []seamDef{{name: "c_hot", coef: []float64{0, 0, 1, -1, 0, 0}}}
	}
	res, err := seamPropagateN(func() ([]T, error) {
		p, e := plain(values[0], values[1], values[2], values[3], values[4], values[5])
		return p[:], e
	}, m, values, stdDevs, corr, limits)
	copy(out[:], res)
	return out, err
}

// CounterflowTemperaturesAtPropagate is the slice form of
// CounterflowTemperaturesAt (tHotIn, tColdIn, cHot, cCold, ua, z). It gives one
// Result for the hot and one for the cold temperature.
func CounterflowTemperaturesAtPropagate[T Float](values, stdDevs []T, corr [][]T) ([2]Result[T], error) {
	return profilePropagate(CounterflowTemperaturesAt[T], false, values, stdDevs, corr)
}

// CounterflowTemperaturesAtU takes one Measured for each input.
func CounterflowTemperaturesAtU[T Float](tHotIn, tColdIn, cHot, cCold, ua, z Measured[T]) ([2]Result[T], error) {
	v, s := splitMeasured(tHotIn, tColdIn, cHot, cCold, ua, z)
	return profileU(CounterflowTemperaturesAtPropagate(v, s, nil))
}

// ParallelFlowTemperaturesAtPropagate is the slice form of ParallelFlowTemperaturesAt.
func ParallelFlowTemperaturesAtPropagate[T Float](values, stdDevs []T, corr [][]T) ([2]Result[T], error) {
	return profilePropagate(ParallelFlowTemperaturesAt[T], true, values, stdDevs, corr)
}

// ParallelFlowTemperaturesAtU takes one Measured for each input.
func ParallelFlowTemperaturesAtU[T Float](tHotIn, tColdIn, cHot, cCold, ua, z Measured[T]) ([2]Result[T], error) {
	v, s := splitMeasured(tHotIn, tColdIn, cHot, cCold, ua, z)
	return profileU(ParallelFlowTemperaturesAtPropagate(v, s, nil))
}

func profileU[T Float](r [2]Result[T], err error) ([2]Result[T], error) {
	r[0].Gradient, r[1].Gradient = nil, nil
	return r, err
}
