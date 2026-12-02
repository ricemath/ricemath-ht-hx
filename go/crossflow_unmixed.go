package hthx

// poissonWindow returns relative Poisson weights about the mode, with tails
// truncated below epsilon squared. Indices remain exact through NTU 1e6.
func poissonWindow[T Float](z T) (lo, hi uint64, rHi, total T) {
	eps2 := epsilon[T]() * epsilon[T]()
	mode := uint64(z)
	m, r, total := mode, T(1), T(1)
	for {
		r = r * z / T(m+1)
		m++
		total += r
		if r <= eps2 {
			break
		}
	}
	hi, rHi = m, r
	m, r = mode, 1
	for m > 0 {
		r = r * T(m) / z
		m--
		total += r
		if r <= eps2 {
			break
		}
	}
	return m, hi, rHi, total
}

// CrossflowUnmixedEffectiveness returns sum(P(n+1,ntu)*P(n+1,cr*ntu))/(cr*ntu),
// where P is the Poisson upper tail. Inputs and effectiveness are dimensionless;
// zero cr gives 1-exp(-ntu), and zero ntu gives zero.
// Errors: InvalidInputError (finite ntu in [0,1e6], then finite cr in [0,1]),
// NoValueError (nonfinite result).
func CrossflowUnmixedEffectiveness[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if ntu > 1e6 {
		return 0, &InvalidInputError{Name: "ntu", Reason: "must be at most 1e6"}
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if ntu == 0 {
		return value(T(0))
	}
	if cr == 0 {
		return value(-expM1(-ntu))
	}
	x, y := ntu, cr*ntu
	lx, hx, rx, totalX := poissonWindow(x)
	ly, hy, ry, totalY := poissonWindow(y)
	top, floor := max(hx, hy), min(lx, ly)
	tx, ty, sum := T(0), T(0), T(0)
	for m := top; m > floor; m-- {
		if lx <= m && m <= hx {
			tx += rx
			rx = rx * T(m) / x
		}
		if ly <= m && m <= hy {
			ty += ry
			ry = ry * T(m) / y
		}
		sum = T((tx/totalX)*(ty/totalY)) + sum
	}
	sum += T(floor)
	return value(sum / y)
}

// CrossflowUnmixedEffectivenessApprox returns the dimensionless approximation
// 1-exp((ntu^0.22/cr)*(exp(-cr*ntu^0.78)-1)); at cr=0 it is 1-exp(-ntu).
// Errors: InvalidInputError (finite nonnegative ntu, then finite cr in [0,1]),
// NoValueError (nonfinite result). Use CrossflowUnmixedEffectiveness for the exact series.
func CrossflowUnmixedEffectivenessApprox[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if ntu == 0 {
		return value(T(0))
	}
	inner := -ntu
	if cr != 0 {
		p22 := exp(T(0.22) * ln(ntu))
		p78 := exp(T(0.78) * ln(ntu))
		inner = p22 * expM1(-(cr * p78)) / cr
	}
	return value(-expM1(inner))
}
