package hthx

// Effectiveness returns dimensionless Q/(Cmin*deltaT) for arrangement, using
// its NTU relation. ntu=UA/Cmin and cr=Cmin/Cmax are dimensionless.
// It preserves each relation's InvalidInputError and NoValueError.
// An unknown arrangement kind returns InvalidInputError for arrangement.
func Effectiveness[T Float](arrangement Arrangement, ntu T, cr T) (T, error) {
	switch arrangement.Kind {
	case ArrangementCounterflow:
		return CounterflowEffectiveness(ntu, cr)
	case ArrangementParallelFlow:
		return ParallelFlowEffectiveness(ntu, cr)
	case ArrangementShellTube:
		return ShellTubeEffectiveness(ntu, cr, arrangement.ShellPasses)
	case ArrangementCrossflowUnmixed:
		return CrossflowUnmixedEffectiveness(ntu, cr)
	case ArrangementCrossflowCmaxMixed:
		return CrossflowCmaxMixedEffectiveness(ntu, cr)
	case ArrangementCrossflowCminMixed:
		return CrossflowCminMixedEffectiveness(ntu, cr)
	case ArrangementCrossflowBothMixed:
		return CrossflowBothMixedEffectiveness(ntu, cr)
	default:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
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

// Rate returns duty Q=eps*Cmin*(tHotIn-tColdIn) and both outlet temperatures.
// Temperatures share one unit; capacities and ua share conductance units
// (e.g. W/K), giving duty in W. InvalidInputError checks inlets, capacities,
// then ua in argument order, followed by Effectiveness errors for derived NTU.
// NoValueError reports a nonfinite duty or outlet temperature.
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
	hot, err := value(tHotIn - T((e*(cmin/cHot))*dt))
	if err != nil {
		return Rating[T]{}, err
	}
	cold, err := value(tColdIn + T((e*(cmin/cCold))*dt))
	if err != nil {
		return Rating[T]{}, err
	}
	return Rating[T]{Duty: duty, THotOut: hot, TColdOut: cold}, nil
}

// Ntu returns dimensionless UA/Cmin by inverting the arrangement's effectiveness
// relation. effectiveness and cr are dimensionless. It preserves inverse errors;
// both-mixed crossflow or an unknown kind returns InvalidInputError for arrangement.
// NoValueError reports effectiveness at or above the arrangement's limit.
func Ntu[T Float](arrangement Arrangement, effectiveness T, cr T) (T, error) {
	switch arrangement.Kind {
	case ArrangementCounterflow:
		return CounterflowNtu(effectiveness, cr)
	case ArrangementParallelFlow:
		return ParallelFlowNtu(effectiveness, cr)
	case ArrangementShellTube:
		return ShellTubeNtu(effectiveness, cr, arrangement.ShellPasses)
	case ArrangementCrossflowUnmixed:
		return CrossflowUnmixedNtu(effectiveness, cr)
	case ArrangementCrossflowCmaxMixed:
		return CrossflowCmaxMixedNtu(effectiveness, cr)
	case ArrangementCrossflowCminMixed:
		return CrossflowCminMixedNtu(effectiveness, cr)
	case ArrangementCrossflowBothMixed:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "no inverse for crossflow with both fluids mixed"}
	default:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
}

// SizeUa returns UA=Ntu(duty/(Cmin*deltaT),Cr)*Cmin. Temperatures share one
// unit; capacity rates in W/K and duty in W give UA in W/K. InvalidInputError
// checks inlets, capacities, then duty in argument order, followed by Ntu errors.
// Equal inlets return zero for zero duty, otherwise NoValueError; nonfinite
// derived effectiveness or UA also returns NoValueError.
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
