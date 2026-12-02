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
// Inputs and output use one temperature interval unit; ln1p preserves near equality.
// InvalidInputError names the first nonfinite or nonpositive dt_a or dt_b.
// NoValueError means the result is nonfinite.
func LogMeanTemperatureDifference[T Float](dtA T, dtB T) (T, error) {
	if err := checkPositive("dt_a", dtA); err != nil {
		return 0, err
	}
	if err := checkPositive("dt_b", dtB); err != nil {
		return 0, err
	}
	return value(logMean(dtA, dtB))
}

func checkTemperatures[T Float](thi, tho, tci, tco T) error {
	if err := checkFinite("t_hot_in", thi); err != nil {
		return err
	}
	if err := checkFinite("t_hot_out", tho); err != nil {
		return err
	}
	if err := checkFinite("t_cold_in", tci); err != nil {
		return err
	}
	return checkFinite("t_cold_out", tco)
}

func endDifferenceMean[T Float](a, b T) (T, error) {
	if !isFinite(a) || a <= 0 || !isFinite(b) || b <= 0 {
		return 0, &NoValueError{Reason: "end temperature differences must be finite and greater than zero"}
	}
	return value(logMean(a, b))
}

// CounterflowLmtd returns logMean(tHotIn-tColdOut,tHotOut-tColdIn).
// Temperatures share one scale; the result is an interval in that scale.
// InvalidInputError names the first nonfinite temperature in argument order.
// NoValueError means an end difference is nonpositive/nonfinite or the result is nonfinite.
func CounterflowLmtd[T Float](tHotIn T, tHotOut T, tColdIn T, tColdOut T) (T, error) {
	if err := checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut); err != nil {
		return 0, err
	}
	return endDifferenceMean(tHotIn-tColdOut, tHotOut-tColdIn)
}

// ParallelFlowLmtd returns logMean(tHotIn-tColdIn,tHotOut-tColdOut).
// Temperatures share one scale; the result is an interval in that scale.
// InvalidInputError names the first nonfinite temperature in argument order.
// NoValueError means an end difference is nonpositive/nonfinite or the result is nonfinite.
func ParallelFlowLmtd[T Float](tHotIn T, tHotOut T, tColdIn T, tColdOut T) (T, error) {
	if err := checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut); err != nil {
		return 0, err
	}
	return endDifferenceMean(tHotIn-tColdIn, tHotOut-tColdOut)
}

// PAndR returns dimensionless [P,R]: P=(tOut-tIn)/(tOtherIn-tIn),
// R=(tOtherIn-tOtherOut)/(tOut-tIn). All temperatures use one scale.
// InvalidInputError names the first nonfinite input in argument order.
// NoValueError means a difference or ratio is nonfinite, P is outside [0,1], or R<0.
func PAndR[T Float](tIn T, tOut T, tOtherIn T, tOtherOut T) ([2]T, error) {
	if err := checkFinite("t_in", tIn); err != nil {
		return [2]T{}, err
	}
	if err := checkFinite("t_out", tOut); err != nil {
		return [2]T{}, err
	}
	if err := checkFinite("t_other_in", tOtherIn); err != nil {
		return [2]T{}, err
	}
	if err := checkFinite("t_other_out", tOtherOut); err != nil {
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
// All temperatures use one scale; the result is a temperature interval.
// InvalidInputError names the first nonfinite temperature or unsupported arrangement.
// Errors from PAndR, CorrectionFactor and CounterflowLmtd propagate; nonfinite results give NoValueError.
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
// Temperatures use one scale; duty must be finite and nonnegative.
// InvalidInputError checks temperatures in argument order, then duty.
// MeanTemperatureDifference errors propagate; a nonfinite quotient gives NoValueError.
func UaFromTemperatures[T Float](arrangement Arrangement, tHotIn T, tHotOut T, tColdIn T, tColdOut T, duty T) (T, error) {
	if err := checkTemperatures(tHotIn, tHotOut, tColdIn, tColdOut); err != nil {
		return 0, err
	}
	if err := checkNonNegative("duty", duty); err != nil {
		return 0, err
	}
	mean, err := MeanTemperatureDifference(arrangement, tHotIn, tHotOut, tColdIn, tColdOut)
	if err != nil {
		return 0, err
	}
	return value(duty / mean)
}
