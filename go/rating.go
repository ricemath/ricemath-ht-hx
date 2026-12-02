package hthx

// Effectiveness returns dimensionless Q/(Cmin*deltaT) from ntu=UA/Cmin, cr=Cmin/Cmax.
// It preserves relation errors; unknown kinds give InvalidInputError for arrangement.
func Effectiveness[T Float](arrangement Arrangement, ntu T, cr T) (T, error) {
	functions := [...]func(T, T) (T, error){
		ArrangementCounterflow:        CounterflowEffectiveness[T],
		ArrangementParallelFlow:       ParallelFlowEffectiveness[T],
		ArrangementShellTube:          func(n, c T) (T, error) { return ShellTubeEffectiveness(n, c, arrangement.ShellPasses) },
		ArrangementCrossflowUnmixed:   CrossflowUnmixedEffectiveness[T],
		ArrangementCrossflowCmaxMixed: CrossflowCmaxMixedEffectiveness[T],
		ArrangementCrossflowCminMixed: CrossflowCminMixedEffectiveness[T],
		ArrangementCrossflowBothMixed: CrossflowBothMixedEffectiveness[T],
	}
	if int(arrangement.Kind) >= len(functions) {
		return 0, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
	return functions[arrangement.Kind](ntu, cr)
}

func checkRatingInputs[T Float](tHotIn, tColdIn, cHot, cCold T) error {
	if err := checkFinite("t_hot_in", tHotIn); err != nil {
		return err
	}
	if err := checkFinite("t_cold_in", tColdIn); err != nil {
		return err
	}
	if tColdIn > tHotIn {
		return &InvalidInputError{Name: "t_cold_in", Reason: "must be at most t_hot_in"}
	}
	if err := checkPositive("c_hot", cHot); err != nil {
		return err
	}
	return checkPositive("c_cold", cCold)
}

// Rate returns Q=eps*Cmin*(tHotIn-tColdIn) and outlet temperatures. Temperatures
// share one unit; capacities and ua in W/K give duty in W. InvalidInputError
// checks inlets, capacities, then ua before Effectiveness errors for derived NTU.
// NoValueError reports nonfinite results.
func Rate[T Float](arrangement Arrangement, tHotIn T, tColdIn T, cHot T, cCold T, ua T) (Rating[T], error) {
	if err := checkRatingInputs(tHotIn, tColdIn, cHot, cCold); err != nil {
		return Rating[T]{}, err
	}
	if err := checkNonNegative("ua", ua); err != nil {
		return Rating[T]{}, err
	}
	cmin, cmax := fmin(cHot, cCold), fmax(cHot, cCold)
	cr, ntu := cmin/cmax, ua/cmin
	e, err := Effectiveness(arrangement, ntu, cr)
	if err != nil {
		return Rating[T]{}, err
	}
	dt := tHotIn - tColdIn
	duty, err := value((e * cmin) * dt)
	if err != nil {
		return Rating[T]{}, err
	}
	pair, err := profilePair(tHotIn-T((e*(cmin/cHot))*dt), tColdIn+T((e*(cmin/cCold))*dt))
	return Rating[T]{Duty: duty, THotOut: pair[0], TColdOut: pair[1]}, err
}

// Ntu inverts effectiveness to dimensionless UA/Cmin, preserving inverse errors.
// Both-mixed or unknown arrangements give InvalidInputError for arrangement;
// NoValueError reports effectiveness at or above the arrangement limit.
func Ntu[T Float](arrangement Arrangement, effectiveness T, cr T) (T, error) {
	if arrangement.Kind == ArrangementCrossflowBothMixed {
		return 0, &InvalidInputError{Name: "arrangement", Reason: "no inverse for crossflow with both fluids mixed"}
	}
	functions := [...]func(T, T) (T, error){
		ArrangementCounterflow:        CounterflowNtu[T],
		ArrangementParallelFlow:       ParallelFlowNtu[T],
		ArrangementShellTube:          func(e, c T) (T, error) { return ShellTubeNtu(e, c, arrangement.ShellPasses) },
		ArrangementCrossflowUnmixed:   CrossflowUnmixedNtu[T],
		ArrangementCrossflowCmaxMixed: CrossflowCmaxMixedNtu[T],
		ArrangementCrossflowCminMixed: CrossflowCminMixedNtu[T],
	}
	if int(arrangement.Kind) >= len(functions) {
		return 0, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
	return functions[arrangement.Kind](effectiveness, cr)
}

// SizeUa returns UA=Ntu(duty/(Cmin*deltaT),Cr)*Cmin. Temperatures share one unit;
// capacities in W/K and duty in W give UA in W/K. InvalidInputError checks
// inlets, capacities, then duty before Ntu errors. Equal inlets with positive duty
// or nonfinite derived effectiveness or UA give NoValueError.
func SizeUa[T Float](arrangement Arrangement, tHotIn T, tColdIn T, cHot T, cCold T, duty T) (T, error) {
	if err := checkRatingInputs(tHotIn, tColdIn, cHot, cCold); err != nil {
		return 0, err
	}
	if err := checkNonNegative("duty", duty); err != nil {
		return 0, err
	}
	cmin, cmax := fmin(cHot, cCold), fmax(cHot, cCold)
	dt := tHotIn - tColdIn
	if dt == 0 {
		if duty == 0 {
			return value(T(0))
		}
		return 0, &NoValueError{Reason: "equal inlet temperatures need a zero duty"}
	}
	e, err := value(duty / (cmin * dt))
	if err != nil {
		return 0, err
	}
	units, err := Ntu(arrangement, e, cmin/cmax)
	if err != nil {
		return 0, err
	}
	return value(units * cmin)
}
