package hthx

import "math"

// Uncertain forms of the shell-and-tube, series and rating functions. They use
// the types, the propagation and the seam core of uncertain.go and
// uncertain_seam.go; the derivatives follow src/uncertain_part3.rs and
// src/uncertain_calls.rs. A shell count, a unit count and an arrangement stay
// exact arguments.

func (a dual) sqrt() dual {
	s := math.Sqrt(a.v)
	return a.chain(s, 0.5/s)
}

// kd is the constant x with as many derivative slots as like.
func kd(x float64, like dual) dual { return dualConst(x, len(like.d)) }

// seriesEffD is the counterflow series of n units from the unit effectiveness e.
// The point cr = 1 is written with the first term of the limit in d = 1 - cr.
func seriesEffD(e, cr dual, n uint32) dual {
	one, nn := kd(1, e), kd(float64(n), e)
	d := one.sub(cr)
	w := e.div(one.sub(e))
	if d.v == 0 {
		nw := nn.mul(w)
		e0 := nw.div(nw.add(one))
		slope := e0.v * e0.v * (float64(n) - 1) / (2 * float64(n))
		return e0.add(d.mul(kd(slope, e)))
	}
	g := nn.mul(w.mul(d).ln1p()).expM1()
	return one.div(one.add(d.div(g)))
}

// seriesUnitD is the inverse of seriesEffD.
func seriesUnitD(e, cr dual, n uint32) dual {
	one, nn := kd(1, e), kd(float64(n), e)
	d := one.sub(cr)
	if d.v == 0 {
		f0 := e.div(nn.sub(nn.sub(one).mul(e)))
		a := e.v / (1 - e.v)
		c := a / float64(n)
		slope := -c * a * (float64(n) - 1) / (2 * float64(n) * (c + 1) * (c + 1))
		return f0.add(d.mul(kd(slope, e)))
	}
	h := e.mul(d).div(one.sub(e)).ln1p().div(nn).expM1()
	return h.div(h.add(d))
}

// seriesCounterflowGrad is the gradient (effectiveness, cr) of the series
// effectiveness (inverse false) or of its inverse.
func seriesCounterflowGrad(inverse bool, x, cr float64, n uint32) []float64 {
	if n == 1 || x == 0 {
		return []float64{1, 0}
	}
	if x == 1 {
		f := float64(n)
		switch {
		case !inverse && cr == 1:
			return []float64{1 / f, 0}
		case !inverse:
			return []float64{0, 0}
		case cr == 1:
			return []float64{f, 0}
		}
		return []float64{math.Inf(1), 0}
	}
	d := seed([]float64{x, cr})
	if inverse {
		return seriesUnitD(d[0], d[1], n).d
	}
	return seriesEffD(d[0], d[1], n).d
}

func shellTubeEffD(x, cr dual, n uint32) dual {
	one, two, nn := kd(1, x), kd(2, x), kd(float64(n), x)
	s := one.add(cr.mul(cr)).sqrt()
	e := x.div(nn).mul(s).neg().expM1()
	e1 := two.neg().mul(e).div(s.mul(two.add(e)).sub(one.add(cr).mul(e)))
	if n == 1 {
		return e1
	}
	return seriesEffD(e1, cr, n)
}

func shellTubeEffGrad(x, cr float64, n uint32) []float64 {
	if x == 0 {
		return []float64{1, 0}
	}
	d := seed([]float64{x, cr})
	return shellTubeEffD(d[0], d[1], n).d
}

func shellTubeNtuGrad(v, cr float64, n uint32) []float64 {
	if v == 0 {
		return []float64{1, 0}
	}
	d := seed([]float64{v, cr})
	e, c := d[0], d[1]
	one, two, nn := kd(1, e), kd(2, e), kd(float64(n), e)
	e1 := e
	if n != 1 {
		e1 = seriesUnitD(e, c, n)
	}
	s := one.add(c.mul(c)).sqrt()
	q := two.div(e1).sub(one.add(c)).div(s)
	return nn.mul(two.div(q.sub(one)).ln1p().div(s)).d
}

func seriesParallelGrad(inverse bool, v []float64, n uint32) []float64 {
	d := seed(v)
	one, nn := kd(1, d[0]), kd(float64(n), d[0])
	s := one.add(d[1])
	l := d[0].neg().mul(s).ln1p()
	if inverse {
		return l.div(nn).expM1().neg().div(s).d
	}
	return l.mul(nn).expM1().neg().div(s).d
}

// ---------------------------------------------------------------------------
// Shell and tube, series.

var (
	limUnitEff = limit{"unit_effectiveness", 0, 1}
	limSeries  = []limit{limUnitEff, limCr}
)

// ShellTubeEffectivenessPropagate is the slice form of ShellTubeEffectiveness
// (ntu, cr); the shell count stays an exact argument.
func ShellTubeEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T, shellPasses uint32) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return ShellTubeEffectiveness(a, b, shellPasses) },
		func(v []float64) ([]float64, error) { return shellTubeEffGrad(v[0], v[1], shellPasses), nil },
		values, stdDevs, corr, []limit{limNtu, limCr}, true)
}

// ShellTubeEffectivenessU takes one Measured for each real input.
func ShellTubeEffectivenessU[T Float](ntu, cr Measured[T], shellPasses uint32) (Result[T], error) {
	v, s := splitMeasured(ntu, cr)
	return propagateU(ShellTubeEffectivenessPropagate(v, s, nil, shellPasses))
}

// ShellTubeNtuPropagate is the slice form of ShellTubeNtu (effectiveness, cr).
func ShellTubeNtuPropagate[T Float](values, stdDevs []T, corr [][]T, shellPasses uint32) (Result[T], error) {
	hi := 1.0
	if len(values) == 2 && values[1] >= 0 && values[1] <= 1 {
		hi = shellLargestEffectiveness(float64(values[1]), shellPasses)
	}
	return pairPropagate(func(a, b T) (T, error) { return ShellTubeNtu(a, b, shellPasses) },
		func(v []float64) ([]float64, error) { return shellTubeNtuGrad(v[0], v[1], shellPasses), nil },
		values, stdDevs, corr, []limit{{"effectiveness", 0, hi}, limCr}, true)
}

// ShellTubeNtuU takes one Measured for each real input.
func ShellTubeNtuU[T Float](effectiveness, cr Measured[T], shellPasses uint32) (Result[T], error) {
	v, s := splitMeasured(effectiveness, cr)
	return propagateU(ShellTubeNtuPropagate(v, s, nil, shellPasses))
}

// SeriesCounterflowEffectivenessPropagate is the slice form of
// SeriesCounterflowEffectiveness (unitEffectiveness, cr).
func SeriesCounterflowEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T, units uint32) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return SeriesCounterflowEffectiveness(a, b, units) },
		func(v []float64) ([]float64, error) { return seriesCounterflowGrad(false, v[0], v[1], units), nil },
		values, stdDevs, corr, limSeries, true)
}

// SeriesCounterflowEffectivenessU takes one Measured for each real input.
func SeriesCounterflowEffectivenessU[T Float](unitEffectiveness, cr Measured[T], units uint32) (Result[T], error) {
	v, s := splitMeasured(unitEffectiveness, cr)
	return propagateU(SeriesCounterflowEffectivenessPropagate(v, s, nil, units))
}

// SeriesCounterflowUnitEffectivenessPropagate is the slice form of
// SeriesCounterflowUnitEffectiveness (effectiveness, cr).
func SeriesCounterflowUnitEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T, units uint32) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return SeriesCounterflowUnitEffectiveness(a, b, units) },
		func(v []float64) ([]float64, error) { return seriesCounterflowGrad(true, v[0], v[1], units), nil },
		values, stdDevs, corr, limEffCr, true)
}

// SeriesCounterflowUnitEffectivenessU takes one Measured for each real input.
func SeriesCounterflowUnitEffectivenessU[T Float](effectiveness, cr Measured[T], units uint32) (Result[T], error) {
	v, s := splitMeasured(effectiveness, cr)
	return propagateU(SeriesCounterflowUnitEffectivenessPropagate(v, s, nil, units))
}

func seriesParallelLimits[T Float](name string, values []T) []limit {
	hi := math.NaN()
	if len(values) == 2 {
		hi = 1 / (1 + float64(values[1]))
	}
	return []limit{{name, 0, hi}, limCr}
}

// SeriesParallelEffectivenessPropagate is the slice form of
// SeriesParallelEffectiveness (unitEffectiveness, cr).
func SeriesParallelEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T, units uint32) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return SeriesParallelEffectiveness(a, b, units) },
		func(v []float64) ([]float64, error) { return seriesParallelGrad(false, v, units), nil },
		values, stdDevs, corr, seriesParallelLimits("unit_effectiveness", values), true)
}

// SeriesParallelEffectivenessU takes one Measured for each real input.
func SeriesParallelEffectivenessU[T Float](unitEffectiveness, cr Measured[T], units uint32) (Result[T], error) {
	v, s := splitMeasured(unitEffectiveness, cr)
	return propagateU(SeriesParallelEffectivenessPropagate(v, s, nil, units))
}

// SeriesParallelUnitEffectivenessPropagate is the slice form of
// SeriesParallelUnitEffectiveness (effectiveness, cr).
func SeriesParallelUnitEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T, units uint32) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return SeriesParallelUnitEffectiveness(a, b, units) },
		func(v []float64) ([]float64, error) { return seriesParallelGrad(true, v, units), nil },
		values, stdDevs, corr, seriesParallelLimits("effectiveness", values), true)
}

// SeriesParallelUnitEffectivenessU takes one Measured for each real input.
func SeriesParallelUnitEffectivenessU[T Float](effectiveness, cr Measured[T], units uint32) (Result[T], error) {
	v, s := splitMeasured(effectiveness, cr)
	return propagateU(SeriesParallelUnitEffectivenessPropagate(v, s, nil, units))
}

// ---------------------------------------------------------------------------
// Correction factor and the largest P.

func shellTubeMaxPD(r dual, n uint32) dual {
	one := kd(1, r)
	if r.v == 0 {
		return one
	}
	s := one.add(r.mul(r)).sqrt()
	p1 := kd(2, r).div(one.add(r).add(s))
	if n == 1 {
		return p1
	}
	return seriesEffD(p1, r, n) // the series of n shells, with the limit slope at r = 1
}

// ShellTubeMaxPPropagate is the slice form of ShellTubeMaxP (r).
func ShellTubeMaxPPropagate[T Float](values, stdDevs []T, corr [][]T, shellPasses uint32) (Result[T], error) {
	if err := checkLen(values, stdDevs, 1); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return ShellTubeMaxP(values[0], shellPasses) },
		func(v []float64) ([]float64, error) { return shellTubeMaxPD(seed(v)[0], shellPasses).d, nil },
		values, stdDevs, corr, []limit{{"r", 0, math.Inf(1)}}, true)
}

// ShellTubeMaxPU takes one Measured for r.
func ShellTubeMaxPU[T Float](r Measured[T], shellPasses uint32) (Result[T], error) {
	v, s := splitMeasured(r)
	return propagateU(ShellTubeMaxPPropagate(v, s, nil, shellPasses))
}

func shellTubeCorrectionD(p, r dual, n uint32) dual {
	one := kd(1, p)
	if p.v == 0 || r.v == 0 {
		return one
	}
	p1 := p
	if n != 1 {
		p1 = seriesUnitD(p, r, n) // with the limit slope at r = 1
	}
	s := one.add(r.mul(r)).sqrt()
	lo := kd(2, p).sub(p1.mul(r.add(one).add(s)))
	d := one.sub(r)
	var num dual
	if d.v == 0 {
		// first two terms of the limit in d, so that the slope in r is kept
		q := one.sub(p1.mul(r))
		num = p1.div(q).add(p1.mul(p1).mul(d).div(kd(2, p).mul(q).mul(q)))
	} else {
		num = p1.mul(d).neg().div(one.sub(p1.mul(r))).ln1p().div(d.neg())
	}
	den := kd(2, p).mul(p1).mul(s).div(lo).ln1p()
	return s.mul(num).div(den)
}

// ShellTubeCorrectionFactorPropagate is the slice form of
// ShellTubeCorrectionFactor (p, r).
func ShellTubeCorrectionFactorPropagate[T Float](values, stdDevs []T, corr [][]T, shellPasses uint32) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return ShellTubeCorrectionFactor(a, b, shellPasses) },
		func(v []float64) ([]float64, error) {
			d := seed(v)
			return shellTubeCorrectionD(d[0], d[1], shellPasses).d, nil
		}, values, stdDevs, corr, limPR, true)
}

// ShellTubeCorrectionFactorU takes one Measured for each real input.
func ShellTubeCorrectionFactorU[T Float](p, r Measured[T], shellPasses uint32) (Result[T], error) {
	v, s := splitMeasured(p, r)
	return propagateU(ShellTubeCorrectionFactorPropagate(v, s, nil, shellPasses))
}

var limPR = []limit{{"p", 0, 1}, {"r", 0, math.Inf(1)}}

// correctionFactorExact is the gradient (p, r) of CorrectionFactor with the
// branches of the plain formula: the counterflow NTU over the NTU of the
// arrangement at (P, R) or (P R, 1/R).
func correctionFactorExact(a Arrangement, v []float64) ([]float64, error) {
	d := seed(v)
	p, r := d[0], d[1]
	switch a.Kind {
	case ArrangementShellTube:
		return shellTubeCorrectionD(p, r, a.ShellPasses).d, nil
	case ArrangementCounterflow:
		return []float64{0, 0}, nil
	case ArrangementParallelFlow, ArrangementCrossflowUnmixed, ArrangementCrossflowCmaxMixed,
		ArrangementCrossflowCminMixed, ArrangementCrossflowBothMixed:
		// the NTU ratio below
	}
	if v[0] <= 0 {
		return []float64{0, 0}, nil
	}
	e, cr := p, r
	if v[1] > 1 {
		e, cr = p.mul(r), kd(1, r).div(r)
	}
	nc, gc := counterflowNtuGrad(e.v, cr.v)
	ntuC := compose(nc, gc, e, cr)
	var ntuA dual
	switch a.Kind {
	case ArrangementParallelFlow:
		na, ga := parallelNtuGrad(e.v, cr.v)
		ntuA = compose(na, ga, e, cr)
	case ArrangementCrossflowCmaxMixed:
		ntuA = cmaxMixedNtuDual(e, cr)
	case ArrangementCrossflowCminMixed:
		ntuA = cminMixedNtuDual(e, cr)
	case ArrangementCrossflowUnmixed:
		n, err := CrossflowUnmixedNtu(e.v, cr.v)
		if err != nil {
			return nil, err
		}
		g, err := unmixedNtuGradient([]float64{e.v, cr.v})
		if err != nil {
			return nil, err
		}
		ntuA = compose(n, [2]float64{g[0], g[1]}, e, cr)
	case ArrangementCounterflow, ArrangementShellTube, ArrangementCrossflowBothMixed:
		return nil, &InvalidInputError{Name: "arrangement", Reason: "no NTU ratio for this arrangement"}
	default:
		return nil, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
	return ntuC.div(ntuA).d, nil
}

// CorrectionFactorPropagate is the slice form of CorrectionFactor (p, r); the
// arrangement stays an exact argument.
func CorrectionFactorPropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(func(a, b T) (T, error) { return CorrectionFactor(arrangement, a, b) },
		func(v []float64) ([]float64, error) { return correctionFactorExact(arrangement, v) },
		values, stdDevs, corr, limPR, true)
}

// CorrectionFactorU takes one Measured for each real input.
func CorrectionFactorU[T Float](arrangement Arrangement, p, r Measured[T]) (Result[T], error) {
	v, s := splitMeasured(p, r)
	return propagateU(CorrectionFactorPropagate(arrangement, v, s, nil))
}

// ---------------------------------------------------------------------------
// Effectiveness and NTU of an arrangement.

func parallelEffD(x, cr dual) dual {
	s := kd(1, x).add(cr)
	return x.mul(s).neg().expM1().neg().div(s)
}

// effectivenessGrad is the gradient (ntu, cr) of Effectiveness.
func effectivenessGrad(a Arrangement, x, cr float64) ([]float64, error) {
	d := seed([]float64{x, cr})
	switch a.Kind {
	case ArrangementCounterflow:
		_, g := counterflowEffectivenessGrad(x, cr)
		return g, nil
	case ArrangementParallelFlow:
		return parallelEffD(d[0], d[1]).d, nil
	case ArrangementShellTube:
		return shellTubeEffGrad(x, cr, a.ShellPasses), nil
	case ArrangementCrossflowUnmixed:
		if x == 0 {
			return []float64{1, 0}, nil
		}
		return effectivenessGradient(x, cr)
	case ArrangementCrossflowCmaxMixed:
		return cmaxMixedEffDual(d[0], d[1]).d, nil
	case ArrangementCrossflowCminMixed:
		return cminMixedEffDual(d[0], d[1]).d, nil
	case ArrangementCrossflowBothMixed:
		return bothMixedEffDual(d[0], d[1]).d, nil
	}
	return nil, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
}

// ntuGrad is the gradient (effectiveness, cr) of Ntu.
func ntuGrad(a Arrangement, e, cr float64) ([]float64, error) {
	d := seed([]float64{e, cr})
	switch a.Kind {
	case ArrangementCounterflow:
		_, g := counterflowNtuGrad(e, cr)
		return g[:], nil
	case ArrangementParallelFlow:
		_, g := parallelNtuGrad(e, cr)
		return g[:], nil
	case ArrangementShellTube:
		return shellTubeNtuGrad(e, cr, a.ShellPasses), nil
	case ArrangementCrossflowUnmixed:
		return unmixedNtuGradient([]float64{e, cr})
	case ArrangementCrossflowCmaxMixed:
		return cmaxMixedNtuDual(d[0], d[1]).d, nil
	case ArrangementCrossflowCminMixed:
		return cminMixedNtuDual(d[0], d[1]).d, nil
	case ArrangementCrossflowBothMixed:
		return nil, &InvalidInputError{Name: "arrangement", Reason: "no inverse for crossflow with both fluids mixed"}
	}
	return nil, &InvalidInputError{Name: "arrangement", Reason: "no inverse for this arrangement"}
}

// EffectivenessPropagate is the slice form of Effectiveness (ntu, cr); the
// arrangement stays an exact argument.
func EffectivenessPropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error) {
	hi := math.Inf(1)
	if arrangement.Kind == ArrangementCrossflowUnmixed {
		hi = 1e6
	}
	return pairPropagate(func(a, b T) (T, error) { return Effectiveness(arrangement, a, b) },
		func(v []float64) ([]float64, error) { return effectivenessGrad(arrangement, v[0], v[1]) },
		values, stdDevs, corr, []limit{{"ntu", 0, hi}, limCr}, true)
}

// EffectivenessU takes one Measured for each real input.
func EffectivenessU[T Float](arrangement Arrangement, ntu, cr Measured[T]) (Result[T], error) {
	v, s := splitMeasured(ntu, cr)
	return propagateU(EffectivenessPropagate(arrangement, v, s, nil))
}

func maxEffectiveness(a Arrangement, cr float64) float64 {
	switch {
	case a.Kind == ArrangementParallelFlow:
		return 1 / (1 + cr)
	case a.Kind == ArrangementShellTube && !math.IsNaN(cr) && cr >= 0 && cr <= 1:
		return shellLargestEffectiveness(cr, a.ShellPasses)
	}
	return 1
}

// NtuPropagate is the slice form of Ntu (effectiveness, cr); the arrangement
// stays an exact argument.
func NtuPropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error) {
	hi := 1.0
	if len(values) == 2 {
		hi = maxEffectiveness(arrangement, float64(values[1]))
	}
	return pairPropagate(func(a, b T) (T, error) { return Ntu(arrangement, a, b) },
		func(v []float64) ([]float64, error) { return ntuGrad(arrangement, v[0], v[1]) },
		values, stdDevs, corr, []limit{{"effectiveness", 0, hi}, limCr}, true)
}

// NtuU takes one Measured for each real input.
func NtuU[T Float](arrangement Arrangement, effectiveness, cr Measured[T]) (Result[T], error) {
	v, s := splitMeasured(effectiveness, cr)
	return propagateU(NtuPropagate(arrangement, v, s, nil))
}

// ---------------------------------------------------------------------------
// Rating.

func ratingLimits(v []float64, last limit) []limit {
	return []limit{
		{"t_hot_in", v[1], math.Inf(1)},
		{"t_cold_in", math.Inf(-1), v[0]},
		{"c_hot", 0, math.Inf(1)},
		{"c_cold", 0, math.Inf(1)},
		last,
	}
}

// rateDualFor is Rate on dual numbers for one side of the seam c_hot = c_cold.
func rateDualFor(a Arrangement, v []dual, hotMin bool) (duty, tho, tco dual, err error) {
	thi, tci, ch, cc, ua := v[0], v[1], v[2], v[3], v[4]
	cmin, cmax := cc, ch
	if hotMin {
		cmin, cmax = ch, cc
	}
	cr := cmin.div(cmax)
	x := ua.div(cmin)
	crv := math.Min(cr.v, 1)
	g, err := effectivenessGrad(a, x.v, crv)
	if err != nil {
		return duty, tho, tco, err
	}
	ev, err := Effectiveness(a, x.v, crv)
	if err != nil {
		return duty, tho, tco, err
	}
	e := compose(ev, [2]float64{g[0], g[1]}, x, cr)
	dt := thi.sub(tci)
	duty = e.mul(cmin).mul(dt)
	tho = thi.sub(e.mul(cmin.div(ch)).mul(dt))
	tco = tci.add(e.mul(cmin.div(cc)).mul(dt))
	return duty, tho, tco, nil
}

// sizeDualFor is SizeUa on dual numbers for one side of the seam.
func sizeDualFor(a Arrangement, v []dual, hotMin bool) (dual, error) {
	thi, tci, ch, cc, duty := v[0], v[1], v[2], v[3], v[4]
	cmin, cmax := cc, ch
	if hotMin {
		cmin, cmax = ch, cc
	}
	dt := thi.sub(tci)
	if dt.v == 0 {
		// The duty is a multiple of dt: the sensitivity to the inlet temperatures is not finite.
		inf := dualConst(0, 5)
		for i := range inf.d {
			inf.d[i] = math.Inf(1)
		}
		return inf, nil
	}
	eps := duty.div(cmin.mul(dt))
	cr := cmin.div(cmax)
	crv := math.Min(cr.v, 1)
	g, err := ntuGrad(a, eps.v, crv)
	if err != nil {
		return dual{}, err
	}
	nv, err := Ntu(a, eps.v, crv)
	if err != nil {
		return dual{}, err
	}
	return compose(nv, [2]float64{g[0], g[1]}, eps, cr).mul(cmin), nil
}

var capacitySeam = []seamDef{{name: "c_hot", coef: []float64{0, 0, 1, -1, 0}}}

func hotIsMin(sides []int) bool { return len(sides) == 0 || sides[0] == 0 }

// RatePropagate is the slice form of Rate (tHotIn, tColdIn, cHot, cCold, ua). It
// gives one Result for each of the duty and the two outlet temperatures; an
// output with no finite derivative has an Err and NaN. The call returns an
// error only when no output is left.
func RatePropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) ([3]Result[T], error) {
	var out [3]Result[T]
	if err := checkLen(values, stdDevs, 5); err != nil {
		for i := range out {
			out[i] = Result[T]{Err: err}
		}
		return out, err
	}
	v := make([]float64, 5)
	for i := range v {
		v[i] = float64(values[i])
	}
	m := seamModel{seams: capacitySeam, eval: func(x []float64, sides []int) ([]float64, [][]float64, error) {
		d, h, c, err := rateDualFor(arrangement, seed(x), hotIsMin(sides))
		if err != nil {
			return nil, nil, err
		}
		return []float64{d.v, h.v, c.v}, [][]float64{d.d, h.d, c.d}, nil
	}}
	res, err := seamPropagateN(func() ([]T, error) {
		r, e := Rate(arrangement, values[0], values[1], values[2], values[3], values[4])
		return []T{r.Duty, r.THotOut, r.TColdOut}, e
	}, m, values, stdDevs, corr, ratingLimits(v, limit{"ua", 0, math.Inf(1)}))
	return fillOutputs[T, [3]Result[T]](res, err)
}

// fillOutputs copies the results into a fixed array; after a failure of the
// whole call every output carries the error.
func fillOutputs[T Float, A ~[3]Result[T]](res []Result[T], err error) (A, error) {
	var out A
	if len(res) < len(out) {
		for i := range out {
			out[i] = Result[T]{Err: err}
		}
		return out, err
	}
	copy(out[:], res)
	return out, err
}

// RateU takes one Measured for each real input.
func RateU[T Float](arrangement Arrangement, tHotIn, tColdIn, cHot, cCold, ua Measured[T]) ([3]Result[T], error) {
	v, s := splitMeasured(tHotIn, tColdIn, cHot, cCold, ua)
	r, err := RatePropagate(arrangement, v, s, nil)
	for i := range r {
		r[i].Gradient = nil
	}
	return r, err
}

// SizeUaPropagate is the slice form of SizeUa (tHotIn, tColdIn, cHot, cCold, duty).
func SizeUaPropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 5); err != nil {
		return Result[T]{Err: err}, err
	}
	v := make([]float64, 5)
	for i := range v {
		v[i] = float64(values[i])
	}
	m := seamModel{seams: capacitySeam, eval: func(x []float64, sides []int) ([]float64, [][]float64, error) {
		s, err := sizeDualFor(arrangement, seed(x), hotIsMin(sides))
		if err != nil {
			return nil, nil, err
		}
		return []float64{s.v}, [][]float64{s.d}, nil
	}}
	return seamPropagate(func() (T, error) {
		return SizeUa(arrangement, values[0], values[1], values[2], values[3], values[4])
	}, m, values, stdDevs, corr, ratingLimits(v, limDuty))
}

// SizeUaU takes one Measured for each real input.
func SizeUaU[T Float](arrangement Arrangement, tHotIn, tColdIn, cHot, cCold, duty Measured[T]) (Result[T], error) {
	v, s := splitMeasured(tHotIn, tColdIn, cHot, cCold, duty)
	return propagateU(SizeUaPropagate(arrangement, v, s, nil))
}
