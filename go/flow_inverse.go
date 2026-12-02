package hthx

// CounterflowNtu returns ln(1+w*d)/d with w=effectiveness/(1-effectiveness)
// and d=1-cr, or w at cr=1. Inputs and NTU are dimensionless.
// Errors: InvalidInputError (finite effectiveness then cr, each in [0,1]),
// NoValueError (effectiveness 1 or nonfinite result).
func CounterflowNtu[T Float](effectiveness T, cr T) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if effectiveness == 1 {
		return 0, aboveLargest()
	}
	w, d := effectiveness/(1-effectiveness), 1-cr
	if d == 0 {
		return value(w)
	}
	return value(ln1p(w*d) / d)
}

// ParallelFlowNtu returns -ln(1-effectiveness*(1+cr))/(1+cr), dimensionless.
// Errors: InvalidInputError (finite effectiveness then cr, each in [0,1]),
// NoValueError (effectiveness at/above 1/(1+cr) or nonfinite result).
func ParallelFlowNtu[T Float](effectiveness T, cr T) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	s := 1 + cr
	u := effectiveness * s
	if u >= 1 {
		return 0, aboveLargest()
	}
	return value(-ln1p(-u) / s)
}

// PhaseChangeNtu returns -ln(1-effectiveness), the dimensionless NTU at cr=0.
// Errors: InvalidInputError (effectiveness must be finite in [0,1]),
// NoValueError (effectiveness 1 or nonfinite result).
func PhaseChangeNtu[T Float](effectiveness T) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if effectiveness == 1 {
		return 0, aboveLargest()
	}
	return value(-ln1p(-effectiveness))
}
