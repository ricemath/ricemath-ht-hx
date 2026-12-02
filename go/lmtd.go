package hthx

func logMean[T Float](a, b T) T {
	lo, hi := fmin(a, b), fmax(a, b)
	if hi == lo {
		return hi
	}
	r := hi / lo
	if r <= 2 {
		return (hi - lo) / ln1p((hi-lo)/lo)
	}
	if isFinite(r) {
		return (hi - lo) / ln(r)
	}
	return (hi - lo) / (ln(hi) - ln(lo))
}

// LogMeanTemperatureDifference returns (dtA-dtB)/ln(dtA/dtB), or dtA at equal ends.
// All values share one interval unit. InvalidInputError names the first invalid dt_a/dt_b;
// both must be positive and finite. NoValueError means a nonfinite result.
func LogMeanTemperatureDifference[T Float](dtA T, dtB T) (T, error) {
	if err := firstInputError(checkPositive("dt_a", dtA), checkPositive("dt_b", dtB)); err != nil {
		return 0, err
	}
	return value(logMean(dtA, dtB))
}

// firstInputError preserves argument-order validation for independent checks.
func firstInputError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}

func checkTemperatures[T Float](thi, tho, tci, tco T) error {
	return firstInputError(checkFinite("t_hot_in", thi), checkFinite("t_hot_out", tho),
		checkFinite("t_cold_in", tci), checkFinite("t_cold_out", tco))
}

func endDifferenceMean[T Float](a, b T) (T, error) {
	if !isFinite(a) || a <= 0 || !isFinite(b) || b <= 0 {
		return 0, &NoValueError{Reason: "end temperature differences must be finite and greater than zero"}
	}
	return value(logMean(a, b))
}

// CounterflowLmtd returns logMean(tHotIn-tColdOut,tHotOut-tColdIn).
// Temperatures share one scale; output is an interval. InvalidInputError names the first
// nonfinite temperature; NoValueError means invalid end differences or a nonfinite result.
func CounterflowLmtd[T Float](tHotIn T, tHotOut T, tColdIn T, tColdOut T) (T, error) {
	if err := checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut); err != nil {
		return 0, err
	}
	return endDifferenceMean(tHotIn-tColdOut, tHotOut-tColdIn)
}

// ParallelFlowLmtd returns logMean(tHotIn-tColdIn,tHotOut-tColdOut).
// Temperatures share one scale; output is an interval. InvalidInputError names the first
// nonfinite temperature; NoValueError means invalid end differences or a nonfinite result.
func ParallelFlowLmtd[T Float](tHotIn T, tHotOut T, tColdIn T, tColdOut T) (T, error) {
	if err := checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut); err != nil {
		return 0, err
	}
	return endDifferenceMean(tHotIn-tColdIn, tHotOut-tColdOut)
}

// PAndR returns dimensionless [P,R]: P=(tOut-tIn)/(tOtherIn-tIn),
// R=(tOtherIn-tOtherOut)/(tOut-tIn), with temperatures in one scale. InvalidInputError
// names the first nonfinite input; NoValueError means invalid differences or P/R domains.
func PAndR[T Float](tIn T, tOut T, tOtherIn T, tOtherOut T) ([2]T, error) {
	if err := firstInputError(checkFinite("t_in", tIn), checkFinite("t_out", tOut), checkFinite("t_other_in", tOtherIn), checkFinite("t_other_out", tOtherOut)); err != nil {
		return [2]T{}, err
	}
	change, inletDifference, otherChange := tOut-tIn, tOtherIn-tIn, tOtherIn-tOtherOut
	p, r := change/inletDifference, otherChange/change
	if !isFinite(change) || !isFinite(inletDifference) || !isFinite(otherChange) || !isFinite(p) || !isFinite(r) || p < 0 || p > 1 || r < 0 {
		return [2]T{}, &NoValueError{Reason: "temperature ratios must be finite, P in [0, 1] and R nonnegative"}
	}
	return [2]T{p, r}, nil
}

// MeanTemperatureDifference returns F*LMTD_counterflow from cold-stream P and R.
// Temperatures share one scale; output is an interval. Input and domain errors propagate
// from PAndR, CorrectionFactor and CounterflowLmtd; a nonfinite result gives NoValueError.
func MeanTemperatureDifference[T Float](arrangement Arrangement, tHotIn T, tHotOut T, tColdIn T, tColdOut T) (T, error) {
	if err := checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut); err != nil {
		return 0, err
	}
	pr, err := PAndR(tColdIn, tColdOut, tHotIn, tHotOut)
	if err != nil {
		return 0, err
	}
	f, err := CorrectionFactor(arrangement, pr[0], pr[1])
	if err != nil {
		return 0, err
	}
	mean, err := CounterflowLmtd(tHotIn, tHotOut, tColdIn, tColdOut)
	if err != nil {
		return 0, err
	}
	return value(f * mean)
}

// UaFromTemperatures returns duty/MeanTemperatureDifference, e.g. W/K for W and K.
// InvalidInputError checks finite temperatures in one scale, then finite nonnegative duty.
// MeanTemperatureDifference errors propagate; a nonfinite quotient gives NoValueError.
func UaFromTemperatures[T Float](arrangement Arrangement, tHotIn T, tHotOut T, tColdIn T, tColdOut T, duty T) (T, error) {
	if err := firstInputError(checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut), checkNonNegative("duty", duty)); err != nil {
		return 0, err
	}
	mean, err := MeanTemperatureDifference(arrangement, tHotIn, tHotOut, tColdIn, tColdOut)
	if err != nil {
		return 0, err
	}
	return value(duty / mean)
}
