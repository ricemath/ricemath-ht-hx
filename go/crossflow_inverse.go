package hthx

// CrossflowUnmixedNtu solves CrossflowUnmixedEffectiveness(ntu,cr)=effectiveness
// by bracketing; at cr=0 it returns -ln(1-effectiveness). All quantities are dimensionless.
// Errors: InvalidInputError (finite effectiveness then cr, each in [0,1]),
// NoValueError (effectiveness 1, target at/above the forward value at NTU 1e6,
// or nonfinite result), NoConvergenceError (solver step limit).
func CrossflowUnmixedNtu[T Float](effectiveness T, cr T) (T, error) {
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
	f := func(n T) (T, error) { return CrossflowUnmixedEffectiveness(fmin(n, T(1e6)), cr) }
	largest, err := f(T(1e6))
	if err != nil {
		return 0, err
	}
	if effectiveness >= largest {
		return 0, aboveLargest()
	}
	n, err := solveMonotone(f, T(0), T(1), growUp, effectiveness)
	if err != nil {
		return 0, err
	}
	return value(n)
}
