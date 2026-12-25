package hthx

// CrossflowBothMixedCorrectionFactor is the LMTD correction factor F of crossflow
// with both fluids mixed, from P and R. R <= 1 uses (P, R); R > 1 uses (P R, 1/R).
// F is the counterflow NTU over the both-mixed NTU at the same point; P = 0 gives 1.
// Errors: InvalidInputError (p then r), NoValueError (P R at or above 1, or above the
// peak effectiveness), NoConvergenceError.
func CrossflowBothMixedCorrectionFactor[T Float](p, r T) (T, error) {
	if !(isFinite(p) && p >= 0 && p <= 1) {
		return 0, &InvalidInputError{Name: "p", Reason: "must be finite and in [0, 1]"}
	}
	if err := checkNonNegative("r", r); err != nil {
		return 0, err
	}
	if p == 0 {
		return value(T(1))
	}
	v, cr := p, r
	if r > 1 {
		v, cr = T(p*r), T(1)/r
	}
	if v >= 1 {
		return 0, &NoValueError{Reason: "P times R is at or above 1"}
	}
	ntuC, err := CounterflowNtu(v, cr)
	if err != nil {
		return 0, err
	}
	ntuB, err := CrossflowBothMixedNtu(v, cr)
	if err != nil {
		return 0, err
	}
	return value(T(ntuC / ntuB))
}

// bothMixedFGradient is the gradient (p, r) of CrossflowBothMixedCorrectionFactor
// with the branches of the plain formula; the both-mixed NTU uses the implicit slope.
func bothMixedFGradient(v []float64) ([]float64, error) {
	d := seed(v)
	p, r := d[0], d[1]
	if p.v == 0 {
		return []float64{0, 0}, nil
	}
	e, cr := p, r
	if r.v > 1 {
		e, cr = p.mul(r), kd(1, r).div(r)
	}
	nc, gc := counterflowNtuGrad(e.v, cr.v)
	ntuC := compose(nc, gc, e, cr)
	n, err := CrossflowBothMixedNtu(e.v, cr.v)
	if err != nil {
		return nil, err
	}
	g := implicitGradient(bothMixedEffDual(dualVar(n, 0, 2), dualVar(cr.v, 1, 2)).d)
	ntuB := compose(n, [2]float64{g[0], g[1]}, e, cr)
	return ntuC.div(ntuB).d, nil
}

// CrossflowBothMixedCorrectionFactorPropagate is the slice form of
// CrossflowBothMixedCorrectionFactor (p, r).
func CrossflowBothMixedCorrectionFactorPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return pairPropagate(CrossflowBothMixedCorrectionFactor[T], bothMixedFGradient, values, stdDevs, corr, limPR, true)
}

// CrossflowBothMixedCorrectionFactorU takes one Measured for each input.
func CrossflowBothMixedCorrectionFactorU[T Float](p, r Measured[T]) (Result[T], error) {
	return pairU(CrossflowBothMixedCorrectionFactor[T], bothMixedFGradient, limPR, p, r)
}
