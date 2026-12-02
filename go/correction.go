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

// ShellTubeCorrectionFactor returns dimensionless F = S*num/den, S = sqrt(1+R²),
// at the single-shell P; num = log((1-P1)/(1-P1*R))/(R-1),
// den = log((2-P1*(R+1-S))/(2-P1*(R+1+S))). At R=1, num=P1/(1-P1).
// InvalidInputError names p, r or shell_passes outside their domains, in that order.
// NoValueError means P reaches its physical limit or the result is nonfinite.
func ShellTubeCorrectionFactor[T Float](p T, r T, shellPasses uint32) (T, error) {
	if err := checkP(p); err != nil {
		return 0, err
	}
	if err := checkNonNegative("r", r); err != nil {
		return 0, err
	}
	if err := checkShellPasses(shellPasses); err != nil {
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

// ShellTubeMaxP returns the dimensionless limiting P of N shells in series.
// One shell has P1=2/(1+R+sqrt(1+R²)); N shells combine its counterflow ratio.
// InvalidInputError names nonfinite or negative r, then zero shell_passes.
// NoValueError means the computed limit is nonfinite.
func ShellTubeMaxP[T Float](r T, shellPasses uint32) (T, error) {
	if err := checkNonNegative("r", r); err != nil {
		return 0, err
	}
	if err := checkShellPasses(shellPasses); err != nil {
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

// CorrectionFactor returns dimensionless F=NTU_counterflow/NTU_arrangement.
// For R>1 it uses effectiveness=P*R and Cr=1/R, otherwise P and R.
// InvalidInputError names p, r, shell_passes or unsupported arrangement.
// NoValueError or NoConvergenceError propagates from the inverses or final ratio.
func CorrectionFactor[T Float](arrangement Arrangement, p T, r T) (T, error) {
	if err := checkP(p); err != nil {
		return 0, err
	}
	if err := checkNonNegative("r", r); err != nil {
		return 0, err
	}
	switch arrangement.Kind {
	case ArrangementShellTube:
		return ShellTubeCorrectionFactor(p, r, arrangement.ShellPasses)
	case ArrangementCrossflowBothMixed:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "no correction factor for crossflow with both fluids mixed"}
	case ArrangementCounterflow:
		return value(T(1))
	case ArrangementParallelFlow, ArrangementCrossflowUnmixed, ArrangementCrossflowCmaxMixed, ArrangementCrossflowCminMixed:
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
	na, err := correctionNtu(arrangement.Kind, v, cr)
	if err != nil {
		return 0, err
	}
	return value(nc / na)
}

func correctionNtu[T Float](kind ArrangementKind, v, cr T) (T, error) {
	switch kind {
	case ArrangementParallelFlow:
		return ParallelFlowNtu(v, cr)
	case ArrangementCrossflowUnmixed:
		return CrossflowUnmixedNtu(v, cr)
	case ArrangementCrossflowCmaxMixed:
		return CrossflowCmaxMixedNtu(v, cr)
	case ArrangementCrossflowCminMixed:
		return CrossflowCminMixedNtu(v, cr)
	case ArrangementCounterflow, ArrangementShellTube, ArrangementCrossflowBothMixed:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "no correction inverse"}
	default:
		return 0, &InvalidInputError{Name: "arrangement", Reason: "unknown arrangement"}
	}
}
