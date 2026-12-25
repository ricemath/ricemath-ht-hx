package hthx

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
