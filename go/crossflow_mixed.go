package hthx

// CrossflowCmaxMixedEffectiveness returns (1-exp(-cr*(1-exp(-ntu))))/cr.
// Inputs and result are dimensionless; cr=0 gives 1-exp(-ntu).
// InvalidInputError checks ntu then cr; NoValueError means a nonfinite result.
func CrossflowCmaxMixedEffectiveness[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	a := -expM1(-ntu)
	if cr == 0 {
		return value(a)
	}
	return value(-expM1(-(cr * a)) / cr)
}

// CrossflowCminMixedEffectiveness returns 1-exp(-(1-exp(-cr*ntu))/cr).
// Inputs and result are dimensionless; cr=0 gives 1-exp(-ntu).
// InvalidInputError checks ntu then cr; NoValueError means a nonfinite result.
func CrossflowCminMixedEffectiveness[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if cr == 0 {
		return value(-expM1(-ntu))
	}
	b := -expM1(-(cr * ntu))
	return value(-expM1(-(b / cr)))
}

// CrossflowBothMixedEffectiveness returns 1/(1/(1-exp(-ntu))+cr/(1-exp(-cr*ntu))-1/ntu).
// Inputs and result are dimensionless. A Bernoulli series avoids cancellation below ntu=1/8.
// InvalidInputError checks ntu then cr; NoValueError means a nonfinite result.
func CrossflowBothMixedEffectiveness[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if ntu == 0 {
		return value(T(0))
	}
	y, c := cr*ntu, 1/ntu
	if y != 0 {
		c = cr / -expM1(-y)
	}
	var h T
	if ntu < 0.125 {
		t2 := ntu * ntu
		c1, c3, c5 := T(1)/T(12), T(1)/T(720), T(1)/T(30240)
		c7, c9 := T(1)/T(1209600), T(1)/T(47900160)
		h = T(c9*t2) - c7
		h = T(h*t2) + c5
		h = T(h*t2) - c3
		h = T(h*t2) + c1
		h = T(h*ntu) + 0.5
	} else {
		h = 1/-expM1(-ntu) - 1/ntu
	}
	return value(1 / (h + c))
}

// CrossflowCmaxMixedNtu returns -ln(1-a), a=-ln(1-cr*effectiveness)/cr.
// Inputs and NTU are dimensionless; cr=0 gives -ln(1-effectiveness).
// InvalidInputError checks effectiveness then cr; NoValueError means a>=1 or a nonfinite result.
func CrossflowCmaxMixedNtu[T Float](effectiveness T, cr T) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if effectiveness == 0 {
		return value(T(0))
	}
	a := effectiveness
	if cr != 0 {
		a = -ln1p(-(cr * effectiveness)) / cr
	}
	if a >= 1 {
		return 0, aboveLargest()
	}
	return value(-ln1p(-a))
}

// CrossflowCminMixedNtu returns -ln(1-b)/cr, b=-cr*ln(1-effectiveness).
// Inputs and NTU are dimensionless; cr=0 gives -ln(1-effectiveness).
// InvalidInputError checks effectiveness then cr; NoValueError means an unattainable or nonfinite result.
func CrossflowCminMixedNtu[T Float](effectiveness T, cr T) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if effectiveness == 0 {
		return value(T(0))
	}
	if effectiveness == 1 {
		return 0, aboveLargest()
	}
	if cr == 0 {
		return value(-ln1p(-effectiveness))
	}
	w := -ln1p(-effectiveness)
	b := cr * w
	if b >= 1 {
		if is32[T]() {
			n, err := CrossflowCminMixedNtu(float64(effectiveness), float64(cr))
			return T(n), err
		}
		n, err := ntuRoundedProduct(float64(cr), float64(w))
		return T(n), err
	}
	return value(-ln1p(-b) / cr)
}

// twoProd returns the rounded product and its exact Dekker residual.
func twoProd(a, b float64) (float64, float64) {
	hi := a * b
	ca, cb := 134217729*a, 134217729*b
	ah, bh := ca-(ca-a), cb-(cb-b)
	al, bl := a-ah, b-bh
	return hi, float64(al*bl) - (((hi - float64(ah*bh)) - float64(al*bh)) - float64(ah*bl))
}

func ntuRoundedProduct(cr, w float64) (float64, error) {
	hi, lo := twoProd(cr, w)
	gap := (1 - hi) - lo
	if gap > 0 {
		return value(-ln(gap) / cr)
	}
	if gap == 0 {
		return value(-ln(epsilon[float64]()*0.5) / cr)
	}
	return 0, aboveLargest()
}

func bothMixedDerivative[T Float](n, cr T) (T, error) {
	t := cr * n
	var h1 T
	if t < 0.125 {
		t2 := t * t
		h1 = T(T(9.0/47900160.0)*t2) - T(7.0/1209600.0)
		h1 = T(h1*t2) + T(5.0/30240.0)
		h1 = T(h1*t2) - T(3.0/720.0)
		h1 = T(h1*t2) + T(1.0/12.0)
	} else {
		a := -expM1(-t)
		h1 = T((1/t)*(1/t)) - exp(-t)/(a*a)
	}
	logCr := ln(cr)
	// Normalize subnormals before Log, matching its mathematical value.
	if cr < T(0x1p-1022) {
		logCr = ln(cr*T(0x1p52)) - T(52*0.6931471805599453)
	}
	return value(T(T(logCr+T(0.5*ln(h1)))+T(n*0.5)) + ln(-expM1(-n)))
}

// CrossflowBothMixedPeak solves d(effectiveness)/d(ntu)=0 and returns [NTU, effectiveness].
// Input cr and both results are dimensionless; cr must lie in (0,1].
// InvalidInputError means invalid cr; NoValueError means zero cr or a nonfinite result.
// NoConvergenceError means the solver reached its step limit.
func CrossflowBothMixedPeak[T Float](cr T) ([2]T, error) {
	if err := checkCapacityRatio(cr); err != nil {
		return [2]T{}, err
	}
	if cr == 0 {
		return [2]T{}, aboveLargest()
	}
	n, err := solveMonotone(func(n T) (T, error) { return bothMixedDerivative(n, cr) }, T(1), T(2), growUp, T(0))
	if err != nil {
		return [2]T{}, err
	}
	if _, err = value(n); err != nil {
		return [2]T{}, err
	}
	e, err := CrossflowBothMixedEffectiveness(n, cr)
	return [2]T{n, e}, err
}

// CrossflowBothMixedNtu solves the both-mixed effectiveness formula on its rising branch.
// Inputs and NTU are dimensionless; cr=0 gives -ln(1-effectiveness).
// InvalidInputError checks effectiveness then cr; NoValueError means at/above the peak or nonfinite result.
// NoConvergenceError means the solver reached its step limit.
func CrossflowBothMixedNtu[T Float](effectiveness T, cr T) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if cr == 0 || effectiveness == 0 {
		return value(-ln1p(-effectiveness))
	}
	p, err := CrossflowBothMixedPeak(cr)
	if err != nil {
		return 0, err
	}
	if effectiveness >= p[1] {
		return 0, aboveLargest()
	}
	n, err := solveMonotone(func(n T) (T, error) { return CrossflowBothMixedEffectiveness(n, cr) }, T(0), p[0], growNo, effectiveness)
	if err != nil {
		return 0, err
	}
	return value(n)
}
