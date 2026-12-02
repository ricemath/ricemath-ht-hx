package hthx

// CounterflowEffectiveness returns (1-exp(-ntu*(1-cr)))/(1-cr*exp(-ntu*(1-cr))),
// with ntu/(1+ntu) at cr=1. Inputs and result are dimensionless.
// InvalidInputError reports ntu then cr outside their domains; NoValueError reports overflow.
func CounterflowEffectiveness[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	d := T(1) - cr
	if d == 0 {
		return value(ntu / (1 + ntu))
	}
	e := expM1(-(ntu * d))
	return value(-e / (d - T(cr*e)))
}

// ParallelFlowEffectiveness returns (1-exp(-ntu*(1+cr)))/(1+cr).
// Inputs and result are dimensionless. InvalidInputError reports ntu then cr
// outside their domains; NoValueError reports a nonfinite result.
func ParallelFlowEffectiveness[T Float](ntu T, cr T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	s := T(1) + cr
	return value(-expM1(-(ntu * s)) / s)
}

// PhaseChangeEffectiveness returns 1-exp(-ntu) for a zero capacity ratio.
// Input and result are dimensionless. InvalidInputError reports nonfinite or
// negative ntu; NoValueError reports a nonfinite result.
func PhaseChangeEffectiveness[T Float](ntu T) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	return value(-expM1(-ntu))
}

func profilePhi[T Float](s T) T {
	if s == 0 {
		return 1
	}
	return -expM1(-s) / s
}

func checkProfilePosition[T Float](z T) error {
	if err := checkFinite("z", z); err != nil {
		return err
	}
	if z < 0 || z > 1 {
		return &InvalidInputError{Name: "z", Reason: "must be in [0, 1]"}
	}
	return nil
}

func profilePair[T Float](hot, cold T) ([2]T, error) {
	h, err := value(hot)
	if err != nil {
		return [2]T{}, err
	}
	c, err := value(cold)
	if err != nil {
		return [2]T{}, err
	}
	return [2]T{h, c}, nil
}

// CounterflowTemperaturesAt returns stream temperatures at area fraction z from
// the hot inlet, using Q=deltaT*ua*z*phi(a*z), a=ua*(1/cHot-1/cCold),
// anchored at the larger end difference. Temperatures share one unit; capacities
// and ua share conductance units. Rate errors precede InvalidInputError for z
// outside [0,1]; NoValueError reports nonfinite temperatures.
func CounterflowTemperaturesAt[T Float](tHotIn T, tColdIn T, cHot T, cCold T, ua T, z T) ([2]T, error) {
	r, err := Rate(Counterflow(), tHotIn, tColdIn, cHot, cCold, ua)
	if err != nil {
		return [2]T{}, err
	}
	if err = checkProfilePosition(z); err != nil {
		return [2]T{}, err
	}
	a := ua * (1/cHot - 1/cCold)
	if a >= 0 {
		q := (tHotIn - r.TColdOut) * ua * z * profilePhi(a*z)
		return profilePair(tHotIn-q/cHot, r.TColdOut-q/cCold)
	}
	w := T(1) - z
	q := (r.THotOut - tColdIn) * ua * w * profilePhi(-a*w)
	return profilePair(r.THotOut+q/cHot, tColdIn+q/cCold)
}

// ParallelFlowTemperaturesAt returns [tHotIn-Q/cHot,tColdIn+Q/cCold], with
// Q=(tHotIn-tColdIn)*ua*z*phi(ua*(1/cHot+1/cCold)*z). z is dimensionless;
// temperatures share one unit and capacities and ua share conductance units.
// Rate errors precede InvalidInputError for z outside [0,1]; NoValueError
// reports nonfinite temperatures.
func ParallelFlowTemperaturesAt[T Float](tHotIn T, tColdIn T, cHot T, cCold T, ua T, z T) ([2]T, error) {
	if _, err := Rate(ParallelFlow(), tHotIn, tColdIn, cHot, cCold, ua); err != nil {
		return [2]T{}, err
	}
	if err := checkProfilePosition(z); err != nil {
		return [2]T{}, err
	}
	b := ua * (1/cHot + 1/cCold)
	q := (tHotIn - tColdIn) * ua * z * profilePhi(b*z)
	return profilePair(tHotIn-q/cHot, tColdIn+q/cCold)
}
