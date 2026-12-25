package hthx

func checkP[T Float](p T) error {
	if isFinite(p) && p >= 0 && p <= 1 {
		return nil
	}
	return &InvalidInputError{Name: "p", Reason: "must be finite, at least 0 and at most 1"}
}

func pOfOneShell[T Float](p, r T, shellPasses uint32) T {
	if shellPasses == 1 {
		return p
	}
	n, d := T(shellPasses), T(1)-r
	if d == 0 {
		return p / (n - T((n-1)*p))
	}
	h := expM1(ln1p(p*d/(1-p)) / n)
	return h / (h + d)
}

// ShellTubeCorrectionFactor returns dimensionless F=S*num/den at the single-shell P1,
// S=sqrt(1+R²), num=log((1-P1)/(1-P1*R))/(R-1), den=log((2-P1*(R+1-S))/(2-P1*(R+1+S))).
// At R=1, num=P1/(1-P1). InvalidInputError checks p, r, shell_passes in order;
// NoValueError means P reaches its physical limit or the result is nonfinite.
func ShellTubeCorrectionFactor[T Float](p, r T, shellPasses uint32) (T, error) {
	if err := firstInputError(checkP(p), checkNonNegative("r", r), checkShellPasses(shellPasses)); err != nil {
		return 0, err
	}
	d := T(1) - r
	if p == 0 || r == 0 {
		return value(T(1))
	}
	if p >= 1 || p*r >= 1 {
		return 0, &NoValueError{Reason: "P is at or above 1, or P times R is at or above 1"}
	}
	p1 := pOfOneShell(p, r, shellPasses)
	s := sqrt(T(1) + T(r*r))
	lo := T(2) - T(p1*(r+1+s))
	if lo <= 0 {
		return 0, &NoValueError{Reason: "P is at or above the largest P of the 1-2 exchanger"}
	}
	num := p1 / (1 - p1)
	if d != 0 {
		num = ln1p(-(p1*d)/(T(1)-T(p1*r))) / (-d)
	}
	den := ln1p(2 * p1 * s / lo)
	return value(s * num / den)
}

// ShellTubeMaxP combines P1=2/(1+R+sqrt(1+R²)) for N shells, giving dimensionless limiting P.
// InvalidInputError checks finite nonnegative r, then positive shell_passes; NoValueError means a nonfinite limit.
func ShellTubeMaxP[T Float](r T, shellPasses uint32) (T, error) {
	if err := firstInputError(checkNonNegative("r", r), checkShellPasses(shellPasses)); err != nil {
		return 0, err
	}
	if r == 0 {
		return value(T(1))
	}
	s := sqrt(T(1) + T(r*r))
	p1 := T(2) / (1 + r + s)
	if shellPasses == 1 {
		return value(p1)
	}
	n := T(shellPasses)
	w, d := p1/(1-p1), T(1)-r
	if d == 0 {
		return value((n * w) / (T(n*w) + T(1)))
	}
	g := expM1(n * ln1p(w*d))
	return value(T(1) / (1 + d/g))
}

// CorrectionFactor returns dimensionless F=NTU_counterflow/NTU_arrangement, using P*R and 1/R for R>1.
// InvalidInputError names p, r, shell_passes or arrangement; inverse and finite-result errors propagate.
func CorrectionFactor[T Float](arrangement Arrangement, p, r T) (T, error) {
	if err := firstInputError(checkP(p), checkNonNegative("r", r)); err != nil {
		return 0, err
	}
	var inverse func(T, T) (T, error)
	switch arrangement.Kind {
	case ArrangementShellTube:
		return ShellTubeCorrectionFactor(p, r, arrangement.ShellPasses)
	case ArrangementCrossflowBothMixed:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "no correction factor for crossflow with both fluids mixed"}
	case ArrangementCounterflow:
		return value(T(1))
	case ArrangementParallelFlow:
		inverse = ParallelFlowNtu[T]
	case ArrangementCrossflowUnmixed:
		inverse = CrossflowUnmixedNtu[T]
	case ArrangementCrossflowCmaxMixed:
		inverse = CrossflowCmaxMixedNtu[T]
	case ArrangementCrossflowCminMixed:
		inverse = CrossflowCminMixedNtu[T]
	default:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
	if p == 0 {
		return value(T(1))
	}
	v, cr := p, r
	if r > 1 {
		v, cr = p*r, T(1)/r
	}
	if v >= 1 {
		return 0, &NoValueError{Reason: "P times R is at or above 1"}
	}
	nc, err := CounterflowNtu(v, cr)
	if err != nil {
		return 0, err
	}
	na, err := inverse(v, cr)
	if err != nil {
		return 0, err
	}
	return value(nc / na)
}

// CrossflowBothMixedCorrectionFactor returns dimensionless F=NTU_counterflow/NTU_both_mixed for crossflow
// with both fluids mixed, using P*R and 1/R for R>1; P=0 gives 1.
// InvalidInputError checks p then r; NoValueError means P times R is at or above 1, or above the peak.
func CrossflowBothMixedCorrectionFactor[T Float](p, r T) (T, error) {
	if err := firstInputError(checkP(p), checkNonNegative("r", r)); err != nil {
		return 0, err
	}
	if p == 0 {
		return value(T(1))
	}
	v, cr := p, r
	if r > 1 {
		v, cr = p*r, T(1)/r
	}
	if v >= 1 {
		return 0, &NoValueError{Reason: "P times R is at or above 1"}
	}
	nc, err := CounterflowNtu(v, cr)
	if err != nil {
		return 0, err
	}
	nb, err := CrossflowBothMixedNtu(v, cr)
	if err != nil {
		return 0, err
	}
	return value(nc / nb)
}
