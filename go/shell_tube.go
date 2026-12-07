package hthx

// ShellTubeEffectiveness returns dimensionless effectiveness for equal shells in
// counterflow series, each with one shell pass and an even number of tube passes.
// With s = sqrt(1+cr²), e1 = 2/(1+cr+s*coth(ntu*s/(2*N))) and
// rho = (1-e1*cr)/(1-e1), the result is (rho^N-1)/(rho^N-cr).
// At cr=1 it is N*e1/(1+(N-1)*e1); at cr=0 it is -expm1(-ntu).
// Dimensionless ntu is total UA/Cmin; cr is Cmin/Cmax. Use consistent UA and Cmin units.
// InvalidInputError reports nonfinite or negative ntu, cr outside finite [0,1],
// or zero shellPasses, checked in argument order. NoValueError reports a nonfinite result.
func ShellTubeEffectiveness[T Float](ntu T, cr T, shellPasses uint32) (T, error) {
	if err := checkNtu(ntu); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if err := checkShellPasses(shellPasses); err != nil {
		return 0, err
	}
	if ntu == 0 {
		return value(T(0))
	}
	if cr == 0 {
		return value(-expM1(-ntu))
	}
	n := T(shellPasses)
	n1 := ntu / n
	s := sqrt(1 + T(cr*cr))
	e := expM1(-(n1 * s))
	e1 := (-2 * e) / (T(s*(2+e)) - T((1+cr)*e))
	if shellPasses == 1 {
		return value(e1)
	}
	return value(shellCombine(e1, cr, n))
}

// ShellTubeNtu returns total dimensionless UA/Cmin from effectiveness v.
// For d=1-cr and h=expm1(log1p(v*d/(1-v))/N), recover e1=h/(h+d).
// At cr=1 use e1=v/(N-(N-1)*v); for one shell e1=v.
// With s=sqrt(1+cr²) and q=(2/e1-(1+cr))/s, NTU=N*log1p(2/(q-1))/s.
// At cr=0, NTU=-log1p(-v). All inputs and the result are dimensionless.
// InvalidInputError reports effectiveness or cr outside finite [0,1], or zero
// shellPasses, in argument order. NoValueError reports effectiveness at or above
// the arrangement limit (including one), or a nonfinite result.
func ShellTubeNtu[T Float](effectiveness T, cr T, shellPasses uint32) (T, error) {
	if err := checkEffectiveness(effectiveness); err != nil {
		return 0, err
	}
	if err := checkCapacityRatio(cr); err != nil {
		return 0, err
	}
	if err := checkShellPasses(shellPasses); err != nil {
		return 0, err
	}
	v := effectiveness
	if v == 0 {
		return value(T(0))
	}
	if v == 1 {
		return 0, aboveLargest()
	}
	if cr == 0 {
		return value(-ln1p(-v))
	}
	// Check the rounded forward supremum before recovering one-shell effectiveness.
	if v >= shellLargestEffectiveness(cr, shellPasses) {
		return 0, aboveLargest()
	}
	n := T(shellPasses)
	d := 1 - cr
	e1 := v
	if shellPasses != 1 {
		if d == 0 {
			e1 = v / (n - T((n-1)*v))
		} else {
			h := expM1(ln1p(v*d/(1-v)) / n)
			e1 = h / (h + d)
		}
	}
	s := sqrt(1 + T(cr*cr))
	q := (2/e1 - (1 + cr)) / s
	if q <= 1 {
		return 0, aboveLargest()
	}
	return value(n * (ln1p(2/(q-1)) / s))
}

func shellLargestEffectiveness[T Float](cr T, shellPasses uint32) T {
	s := sqrt(1 + T(cr*cr))
	e1 := 2 / (1 + cr + s)
	if shellPasses == 1 {
		return e1
	}
	return shellCombine(e1, cr, T(shellPasses))
}

// shellCombine evaluates the stable counterflow combination. Overflow in g is
// allowed: d/g becomes zero and the limiting effectiveness is one.
func shellCombine[T Float](e1, cr, n T) T {
	d := 1 - cr
	w := e1 / (1 - e1)
	if d == 0 {
		return (n * w) / (T(n*w) + 1)
	}
	g := expM1(n * ln1p(w*d))
	return 1 / (1 + d/g)
}

// SeriesCounterflowEffectiveness combines equal units in counterflow series.
// For w=unitEffectiveness/(1-unitEffectiveness) and d=1-cr, the result is
// 1/(1+d/expm1(N*log1p(w*d))). At cr=1 it is N*w/(N*w+1).
// Effectiveness and cr are dimensionless; zero and one are accepted limits.
// InvalidInputError reports effectiveness or cr outside finite [0,1], then zero
// units. The unitEffectiveness argument is named "unit_effectiveness" in errors.
// NoValueError reports a nonfinite result.
func SeriesCounterflowEffectiveness[T Float](unitEffectiveness T, cr T, units uint32) (T, error) {
	if err := checkSeries("unit_effectiveness", unitEffectiveness, cr, units); err != nil {
		return 0, err
	}
	if units == 1 || unitEffectiveness == 0 || unitEffectiveness == 1 {
		return value(unitEffectiveness)
	}
	return value(shellCombine(unitEffectiveness, cr, T(units)))
}

// SeriesCounterflowUnitEffectiveness recovers one equal counterflow unit.
// With d=1-cr and h=expm1(log1p(effectiveness*d/(1-effectiveness))/N),
// the result is h/(h+d). At cr=1 it is effectiveness/(N-(N-1)*effectiveness).
// Effectiveness and cr are dimensionless; zero and one are accepted limits.
// InvalidInputError reports effectiveness or cr outside finite [0,1], then zero
// units. NoValueError reports a nonfinite result.
func SeriesCounterflowUnitEffectiveness[T Float](effectiveness T, cr T, units uint32) (T, error) {
	if err := checkSeries("effectiveness", effectiveness, cr, units); err != nil {
		return 0, err
	}
	if units == 1 || effectiveness == 0 || effectiveness == 1 {
		return value(effectiveness)
	}
	n := T(units)
	d := 1 - cr
	if d == 0 {
		return value(effectiveness / (n - T((n-1)*effectiveness)))
	}
	h := expM1(ln1p(effectiveness*d/(1-effectiveness)) / n)
	return value(h / (h + d))
}

// SeriesParallelEffectiveness combines equal units in parallel-flow series.
// For s=1+cr, the dimensionless result is
// -expm1(N*log1p(-unitEffectiveness*s))/s.
// InvalidInputError reports effectiveness or cr outside finite [0,1], then zero
// units. The unitEffectiveness argument is named "unit_effectiveness" in errors.
// NoValueError reports effectiveness at or above 1/(1+cr), or a nonfinite result.
func SeriesParallelEffectiveness[T Float](unitEffectiveness T, cr T, units uint32) (T, error) {
	if err := checkSeries("unit_effectiveness", unitEffectiveness, cr, units); err != nil {
		return 0, err
	}
	s := 1 + cr
	if unitEffectiveness >= 1/s {
		return 0, aboveLargest()
	}
	if units == 1 || unitEffectiveness == 0 {
		return value(unitEffectiveness)
	}
	n := T(units)
	return value(-expM1(ln1p(-unitEffectiveness*s)*n) / s)
}

// SeriesParallelUnitEffectiveness recovers one equal parallel-flow unit.
// For s=1+cr, the dimensionless result is
// -expm1(log1p(-effectiveness*s)/N)/s.
// InvalidInputError reports effectiveness or cr outside finite [0,1], then zero
// units. NoValueError reports effectiveness at or above 1/(1+cr), or a nonfinite result.
func SeriesParallelUnitEffectiveness[T Float](effectiveness T, cr T, units uint32) (T, error) {
	if err := checkSeries("effectiveness", effectiveness, cr, units); err != nil {
		return 0, err
	}
	s := 1 + cr
	if effectiveness >= 1/s {
		return 0, aboveLargest()
	}
	if units == 1 || effectiveness == 0 {
		return value(effectiveness)
	}
	n := T(units)
	return value(-expM1(ln1p(-effectiveness*s)/n) / s)
}

func checkSeries[T Float](name string, effectiveness, cr T, units uint32) error {
	if err := checkEffectiveness(effectiveness); err != nil {
		return &InvalidInputError{Name: name, Reason: "must be finite, at least 0 and at most 1"}
	}
	if err := checkCapacityRatio(cr); err != nil {
		return err
	}
	if units == 0 {
		return &InvalidInputError{Name: "units", Reason: "must be at least 1"}
	}
	return nil
}
