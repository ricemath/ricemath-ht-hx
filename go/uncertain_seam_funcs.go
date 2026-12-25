package hthx

import "math"

// counterflowEffectivenessGrad gives the value and the gradient (ntu, cr) of the
// counterflow effectiveness, extended across cr = 1. Near cr = 1 the closed form
// loses digits, so the gradient is a quadratic fit through the exact gradient at
// cr = 1 and the closed form at cr = 1 +/- 1e-3.
func counterflowEffectivenessGrad(ntu, cr float64) (val float64, grad []float64) {
	d := 1 - cr
	const h = 1e-3
	if d == 0 {
		n1 := 1 + ntu
		return ntu / n1, []float64{1 / (n1 * n1), -ntu * ntu / (2 * n1 * n1)}
	}
	if math.Abs(d) >= h {
		x := seed([]float64{ntu, cr})
		dd := dualConst(1, 2).add(x[1].neg())
		em := x[0].mul(dd).neg().expM1()
		e := em.neg().div(dd.add(x[1].mul(em).neg()))
		return e.v, e.d
	}
	_, g0 := counterflowEffectivenessGrad(ntu, 1)
	_, gp := counterflowEffectivenessGrad(ntu, 1-h)
	_, gm := counterflowEffectivenessGrad(ntu, 1+h)
	g := make([]float64, 2)
	for i := range g {
		a := (gp[i] - gm[i]) / (2 * h)
		b := (gp[i] + gm[i] - 2*g0[i]) / (2 * h * h)
		g[i] = g0[i] + a*d + b*d*d
	}
	// the value: first order in d around the seam, the closed form is exact enough away from it
	n1 := 1 + ntu
	v := ntu/n1 - d*ntu*ntu/(2*n1*n1)
	return v, g
}

// CounterflowEffectivenessPropagate is the slice form of CounterflowEffectiveness
// (ntu, cr) with an optional correlation matrix (nil is the identity). The seam
// cr = 1 is a corner: both sides are the same function.
func CounterflowEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	m := seamModel{
		seams: []seamDef{{name: "cr", coef: []float64{0, -1}, offset: 1}},
		eval: func(v []float64, _ []int) ([]float64, [][]float64, error) {
			e, g := counterflowEffectivenessGrad(v[0], v[1])
			return []float64{e}, [][]float64{g}, nil
		},
	}
	return seamPropagate(func() (T, error) { return CounterflowEffectiveness(values[0], values[1]) },
		m, values, stdDevs, corr, []limit{limNtu, limCr})
}

// CounterflowEffectivenessU takes one Measured for each input of
// CounterflowEffectiveness, in the same order.
func CounterflowEffectivenessU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	v, s := splitMeasured(ntu, cr)
	return propagateU(CounterflowEffectivenessPropagate(v, s, nil))
}

// logMeanGrad gives the log mean (a - b) / ln(a / b) and its partial derivatives.
// With z = (a - b) / (a + b) and t = atanh z, L = (a + b) z / (2 t); z / t and its
// derivative have series for small z, so there is no 0/0 near a = b.
func logMeanGrad(a, b float64) (val float64, grad []float64) {
	if a == b {
		return a, []float64{0.5, 0.5}
	}
	s := a + b
	z := (a - b) / s
	t := 0.5 * math.Log1p(2*z/(1-z))
	var h, hp float64
	if math.Abs(z) < 1e-2 {
		z2 := z * z
		h = 1 - z2/3 - 4*z2*z2/45
		hp = -2*z/3 - 16*z2*z/45
	} else {
		h = z / t
		hp = (t - z/(1-z*z)) / (t * t)
	}
	return 0.5 * s * h, []float64{
		0.5*h + 0.5*s*hp*2*b/(s*s),
		0.5*h - 0.5*s*hp*2*a/(s*s),
	}
}

var (
	limDtA = limit{"dt_a", 0, math.Inf(1)}
	limDtB = limit{"dt_b", 0, math.Inf(1)}
)

// LogMeanTemperatureDifferencePropagate is the slice form of
// LogMeanTemperatureDifference (dt_a, dt_b). The seam dt_a = dt_b is a corner.
func LogMeanTemperatureDifferencePropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	m := seamModel{
		seams: []seamDef{{name: "dt_a", coef: []float64{1, -1}}},
		eval: func(v []float64, _ []int) ([]float64, [][]float64, error) {
			l, g := logMeanGrad(v[0], v[1])
			return []float64{l}, [][]float64{g}, nil
		},
	}
	return seamPropagate(func() (T, error) { return LogMeanTemperatureDifference(values[0], values[1]) },
		m, values, stdDevs, corr, []limit{limDtA, limDtB})
}

// LogMeanTemperatureDifferenceU takes one Measured for each input of
// LogMeanTemperatureDifference, in the same order.
func LogMeanTemperatureDifferenceU[T Float](dtA, dtB Measured[T]) (Result[T], error) {
	v, s := splitMeasured(dtA, dtB)
	return propagateU(LogMeanTemperatureDifferencePropagate(v, s, nil))
}
