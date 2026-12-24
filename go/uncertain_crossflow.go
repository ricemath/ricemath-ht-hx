package hthx

import (
	"errors"
	"math"
)

// Uncertain forms of the crossflow functions. They use the types and the
// propagation of uncertain.go; the derivatives follow the Rust crate.

func (a dual) exp() dual            { e := math.Exp(a.v); return a.chain(e, e) }
func (a dual) ln() dual             { return a.chain(math.Log(a.v), 1/a.v) }
func (a dual) ln1p() dual           { return a.chain(math.Log1p(a.v), 1/(1+a.v)) }
func (a dual) scale(k float64) dual { return a.chain(a.v*k, k) }
func (a dual) shift(k float64) dual { return a.chain(a.v+k, 1) }

// pairPropagate runs the shared engine for a plain call of two real inputs.
func pairPropagate[T Float](plain func(a, b T) (T, error), grad func(v []float64) ([]float64, error),
	values, stdDevs []T, corr [][]T, limits []limit, strict bool,
) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return plain(values[0], values[1]) }, grad,
		values, stdDevs, corr, limits, strict)
}

// pairU is the U form: exact inputs may have an infinite slope.
func pairU[T Float](plain func(a, b T) (T, error), grad func(v []float64) ([]float64, error),
	limits []limit, a, b Measured[T],
) (Result[T], error) {
	v, s := splitMeasured(a, b)
	r, err := pairPropagate(plain, grad, v, s, nil, limits, false)
	return propagateU(r, err)
}

var (
	limEffNtu = []limit{limNtu, limCr}
	limEffCr  = []limit{limEff, limCr}
)

// effectivenessGradient gives [d/d ntu, d/d cr] of CrossflowUnmixedEffectiveness
// from Q(m; z) = Pr[Poisson(z) >= m]: the result is S / y with S = sum Q(m; x)
// Q(m; y), y = cr x, and dQ(m; z)/dz = pmf(m - 1; z).
func effectivenessGradient(x, cr float64) ([]float64, error) {
	if x == 0 {
		return []float64{1, 0}, nil
	}
	if cr < 0x1p-52 {
		e := math.Exp(-x)
		return []float64{e, -x * x * e / 2}, nil
	}
	y := cr * x
	loX, hiX, rx, totX := poissonWindow(x)
	loY, hiY, ry, totY := poissonWindow(y)
	top, floor := max(hiX, hiY), min(loX, loY)
	var tx, ty, s, sx, sy float64
	for m := top; m > floor; m-- {
		if loX <= m && m <= hiX {
			tx += rx
			rx = rx * float64(m) / x
		}
		if loY <= m && m <= hiY {
			ty += ry
			ry = ry * float64(m) / y
		}
		qx, qy := tx/totX, ty/totY
		var px, py float64
		if loX < m && m-1 <= hiX {
			px = rx / totX
		}
		if loY < m && m-1 <= hiY {
			py = ry / totY
		}
		s += qx * qy
		sx += px * qy
		sy += qx * py
	}
	s += float64(floor)
	return []float64{(sx+cr*sy)/y - s*cr/(y*y), x*sy/y - s*x/(y*y)}, nil
}

// approxGradient gives [d/d ntu, d/d cr] of CrossflowUnmixedEffectivenessApprox.
// At ntu = 0 the slope in ntu is infinite (a power 0.22).
func approxGradient(n, c float64) ([]float64, error) {
	if n == 0 {
		return []float64{math.Inf(1), 0}, nil
	}
	a := math.Exp(0.22 * math.Log(n))
	p := math.Exp(0.78 * math.Log(n))
	if c == 0 {
		w := math.Exp(-n)
		return []float64{w, -w * a * p * p / 2}, nil
	}
	b := math.Expm1(-(c * p))
	eb := math.Exp(-(c * p))
	w := math.Exp(a * b / c)
	dn := (0.22*a/n*b + a*eb*(-c*0.78*p/n)) / c
	dc := a * (-p*eb*c - b) / (c * c)
	return []float64{-w * dn, -w * dc}, nil
}

// CrossflowUnmixedEffectivenessPropagate is the slice form of
// CrossflowUnmixedEffectiveness (ntu, cr).
func CrossflowUnmixedEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowUnmixedEffectiveness[T], func(v []float64) ([]float64, error) {
		return effectivenessGradient(v[0], v[1])
	}, values, stdDevs, corr, limEffNtu, true)
}

// CrossflowUnmixedEffectivenessU takes one Measured for each input.
func CrossflowUnmixedEffectivenessU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowUnmixedEffectiveness[T], func(v []float64) ([]float64, error) {
		return effectivenessGradient(v[0], v[1])
	}, limEffNtu, ntu, cr)
}

// CrossflowUnmixedEffectivenessApproxPropagate is the slice form of
// CrossflowUnmixedEffectivenessApprox (ntu, cr).
func CrossflowUnmixedEffectivenessApproxPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowUnmixedEffectivenessApprox[T], func(v []float64) ([]float64, error) {
		return approxGradient(v[0], v[1])
	}, values, stdDevs, corr, limEffNtu, true)
}

// CrossflowUnmixedEffectivenessApproxU takes one Measured for each input.
func CrossflowUnmixedEffectivenessApproxU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowUnmixedEffectivenessApprox[T], func(v []float64) ([]float64, error) {
		return approxGradient(v[0], v[1])
	}, limEffNtu, ntu, cr)
}

// implicitGradient gives the gradient of an inverse from the gradient g of its
// forward relation at the solution: [1/g0, -g1/g0].
func implicitGradient(g []float64) []float64 { return []float64{1 / g[0], -g[1] / g[0]} }

func unmixedNtuGradient(v []float64) ([]float64, error) {
	n, err := CrossflowUnmixedNtu(v[0], v[1])
	if err != nil {
		return nil, err
	}
	g, err := effectivenessGradient(n, v[1])
	if err != nil {
		return nil, err
	}
	return implicitGradient(g), nil
}

// CrossflowUnmixedNtuPropagate is the slice form of CrossflowUnmixedNtu
// (effectiveness, cr). The derivative is the implicit one.
func CrossflowUnmixedNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowUnmixedNtu[T], unmixedNtuGradient, values, stdDevs, corr, limEffCr, true)
}

// CrossflowUnmixedNtuU takes one Measured for each input.
func CrossflowUnmixedNtuU[T Float](effectiveness, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowUnmixedNtu[T], unmixedNtuGradient, limEffCr, effectiveness, cr)
}

// ---------------------------------------------------------------------------
// The mixed arrangements.

func cmaxMixedEffDual(ntu, cr dual) dual {
	a := ntu.neg().expM1().neg()
	if cr.v == 0 {
		return a
	}
	return cr.mul(a).neg().expM1().neg().div(cr)
}

func cminMixedEffDual(ntu, cr dual) dual {
	if cr.v == 0 {
		return ntu.neg().expM1().neg()
	}
	b := cr.mul(ntu).neg().expM1().neg()
	return b.div(cr).neg().expM1().neg()
}

func bothMixedEffDual(ntu, cr dual) dual {
	one := dualConst(1, len(ntu.d))
	if ntu.v == 0 {
		return dualConst(0, len(ntu.d)) // as the Rust form: the value has no slope
	}
	y := cr.mul(ntu)
	c := one.div(ntu)
	if y.v != 0 {
		c = cr.div(y.neg().expM1().neg())
	}
	var h dual
	if ntu.v < 0.125 {
		t2 := ntu.mul(ntu)
		s := t2.scale(1.0 / 47900160.0).shift(-1.0 / 1209600.0)
		s = s.mul(t2).shift(1.0 / 30240.0)
		s = s.mul(t2).shift(-1.0 / 720.0)
		s = s.mul(t2).shift(1.0 / 12.0)
		h = s.mul(ntu).shift(0.5)
	} else {
		h = one.div(ntu.neg().expM1().neg()).sub(one.div(ntu))
	}
	return one.div(h.add(c))
}

func cmaxMixedNtuDual(e, cr dual) dual {
	if e.v == 0 {
		return dualConst(0, len(e.d))
	}
	a := e
	if cr.v != 0 {
		a = cr.mul(e).neg().ln1p().neg().div(cr)
	}
	return a.neg().ln1p().neg()
}

func cminMixedNtuDual(e, cr dual) dual {
	n := len(e.d)
	if e.v == 0 {
		return dualConst(0, n)
	}
	if cr.v == 0 {
		return e.neg().ln1p().neg()
	}
	w := e.neg().ln1p().neg()
	b := cr.mul(w)
	if b.v >= 1 {
		return dualConst(0, n) // the rounded-product branch has no slope in the Rust form
	}
	return b.neg().ln1p().neg().div(cr)
}

func mixedGrad(f func(a, b dual) dual) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) {
		x := seed(v)
		return f(x[0], x[1]).d, nil
	}
}

func bothMixedNtuGradient(v []float64) ([]float64, error) {
	n, err := CrossflowBothMixedNtu(v[0], v[1])
	if err != nil {
		return nil, err
	}
	x := []dual{dualVar(n, 0, 2), dualVar(v[1], 1, 2)}
	return implicitGradient(bothMixedEffDual(x[0], x[1]).d), nil
}

// CrossflowCmaxMixedEffectivenessPropagate is the slice form of
// CrossflowCmaxMixedEffectiveness (ntu, cr).
func CrossflowCmaxMixedEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowCmaxMixedEffectiveness[T], mixedGrad(cmaxMixedEffDual), values, stdDevs, corr, limEffNtu, true)
}

// CrossflowCmaxMixedEffectivenessU takes one Measured for each input.
func CrossflowCmaxMixedEffectivenessU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowCmaxMixedEffectiveness[T], mixedGrad(cmaxMixedEffDual), limEffNtu, ntu, cr)
}

// CrossflowCminMixedEffectivenessPropagate is the slice form of
// CrossflowCminMixedEffectiveness (ntu, cr).
func CrossflowCminMixedEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowCminMixedEffectiveness[T], mixedGrad(cminMixedEffDual), values, stdDevs, corr, limEffNtu, true)
}

// CrossflowCminMixedEffectivenessU takes one Measured for each input.
func CrossflowCminMixedEffectivenessU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowCminMixedEffectiveness[T], mixedGrad(cminMixedEffDual), limEffNtu, ntu, cr)
}

// CrossflowBothMixedEffectivenessPropagate is the slice form of
// CrossflowBothMixedEffectiveness (ntu, cr).
func CrossflowBothMixedEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowBothMixedEffectiveness[T], mixedGrad(bothMixedEffDual), values, stdDevs, corr, limEffNtu, true)
}

// CrossflowBothMixedEffectivenessU takes one Measured for each input.
func CrossflowBothMixedEffectivenessU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowBothMixedEffectiveness[T], mixedGrad(bothMixedEffDual), limEffNtu, ntu, cr)
}

// CrossflowCmaxMixedNtuPropagate is the slice form of CrossflowCmaxMixedNtu
// (effectiveness, cr).
func CrossflowCmaxMixedNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowCmaxMixedNtu[T], mixedGrad(cmaxMixedNtuDual), values, stdDevs, corr, limEffCr, true)
}

// CrossflowCmaxMixedNtuU takes one Measured for each input.
func CrossflowCmaxMixedNtuU[T Float](effectiveness, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowCmaxMixedNtu[T], mixedGrad(cmaxMixedNtuDual), limEffCr, effectiveness, cr)
}

// CrossflowCminMixedNtuPropagate is the slice form of CrossflowCminMixedNtu
// (effectiveness, cr).
func CrossflowCminMixedNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowCminMixedNtu[T], mixedGrad(cminMixedNtuDual), values, stdDevs, corr, limEffCr, true)
}

// CrossflowCminMixedNtuU takes one Measured for each input.
func CrossflowCminMixedNtuU[T Float](effectiveness, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowCminMixedNtu[T], mixedGrad(cminMixedNtuDual), limEffCr, effectiveness, cr)
}

// CrossflowBothMixedNtuPropagate is the slice form of CrossflowBothMixedNtu
// (effectiveness, cr). The derivative is the implicit one.
func CrossflowBothMixedNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowBothMixedNtu[T], bothMixedNtuGradient, values, stdDevs, corr, limEffCr, true)
}

// CrossflowBothMixedNtuU takes one Measured for each input.
func CrossflowBothMixedNtuU[T Float](effectiveness, cr Measured[T]) (Result[T], error) {
	return pairU(CrossflowBothMixedNtu[T], bothMixedNtuGradient, limEffCr, effectiveness, cr)
}

// peakConditionDual is the condition d(effectiveness)/d(ntu) = 0 on dual numbers.
func peakConditionDual(n, cr dual) dual {
	t := cr.mul(n)
	var h1 dual
	if t.v < 0.125 {
		t2 := t.mul(t)
		s := t2.scale(9.0 / 47900160.0).shift(-7.0 / 1209600.0)
		s = s.mul(t2).shift(5.0 / 30240.0)
		s = s.mul(t2).shift(-3.0 / 720.0)
		h1 = s.mul(t2).shift(1.0 / 12.0)
	} else {
		one := dualConst(1, len(t.d))
		a := t.neg().expM1().neg()
		h1 = one.div(t).mul(one.div(t)).sub(t.neg().exp().div(a.mul(a)))
	}
	return cr.ln().add(h1.ln().scale(0.5)).add(n.scale(0.5)).add(n.neg().expM1().neg().ln())
}

// peakGradient gives the gradient (cr) of output k of the peak: the NTU (0) is
// the root of the condition, so its slope is implicit; k = 1 is the effectiveness.
func peakGradient(k int) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) {
		p, err := CrossflowBothMixedPeak(v[0])
		if err != nil {
			return nil, err
		}
		c := peakConditionDual(dualVar(p[0], 0, 2), dualVar(v[0], 1, 2)).d
		dn := -c[1] / c[0]
		if k == 0 {
			return []float64{dn}, nil
		}
		f := bothMixedEffDual(dualVar(p[0], 0, 2), dualVar(v[0], 1, 2)).d
		return []float64{f[0]*dn + f[1]}, nil
	}
}

// CrossflowBothMixedPeakPropagate is the slice form of CrossflowBothMixedPeak
// (cr). It gives one Result for the NTU and one for the effectiveness at the
// peak; an output with no finite derivative has an UnavailableError in its Err
// and the other output stays normal.
func CrossflowBothMixedPeakPropagate[T Float](values, stdDevs []T, corr [][]T) ([2]Result[T], error) {
	return peakPropagate(values, stdDevs, corr, true)
}

func peakPropagate[T Float](values, stdDevs []T, corr [][]T, strict bool) ([2]Result[T], error) {
	var out [2]Result[T]
	if err := checkLen(values, stdDevs, 1); err != nil {
		out[0], out[1] = Result[T]{Err: err}, Result[T]{Err: err}
		return out, err
	}
	for k := range out {
		r, err := propagate(func() (T, error) {
			p, e := CrossflowBothMixedPeak(values[0])
			return p[k], e
		}, peakGradient(k), values, stdDevs, corr, []limit{limCr}, strict)
		out[k] = r
		if err != nil && !isUnavailable(err) {
			out[1-k] = Result[T]{Err: err}
			return out, err
		}
	}
	return out, nil
}

func isUnavailable(err error) bool {
	var u *UnavailableError
	return errors.As(err, &u)
}

// CrossflowBothMixedPeakU takes one Measured for cr and gives one Result for
// each output (the NTU, then the effectiveness at the peak).
func CrossflowBothMixedPeakU[T Float](cr Measured[T]) ([2]Result[T], error) {
	v, s := splitMeasured(cr)
	out, err := peakPropagate(v, s, nil, false)
	for k := range out {
		out[k].Gradient = nil
	}
	return out, err
}
