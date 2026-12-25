package hthx

func shellG[T Float](x T) T {
	if x < T(1e-8) {
		return 1 - T(x*0.5)
	}
	return -expM1(-x) / x
}

func counterP[T Float](ntu, r T) T {
	if r <= 1 {
		ng := T(ntu * shellG(T(ntu*(1-r))))
		return ng / (1 + T(r*ng))
	}
	ng := T(ntu * shellG(T(ntu*(r-1))))
	return ng / (1 + ng)
}

func parallelP[T Float](ntu, r T) T {
	return -expM1(-T(ntu*(1+r))) / (1 + r)
}

func counterNtuP[T Float](p, r T) (T, error) {
	if p == 0 {
		return 0, nil
	}
	if p >= 1 || T(r*p) >= 1 {
		return 0, aboveLargest()
	}
	if r == 1 {
		return value(p / (1 - p))
	}
	d := 1 - r
	z := T(d*p) / (1 - T(r*p))
	return value(-ln1p(-z) / d)
}

func checkNtu1R[T Float](ntu1, r T) error {
	if err := checkNonNegative("ntu1", ntu1); err != nil {
		return err
	}
	return checkNonNegative("r", r)
}

func checkPR[T Float](p, r T) error {
	if !(isFinite(p) && p >= 0 && p <= 1) {
		return &InvalidInputError{Name: "p", Reason: "must be finite, at least 0 and at most 1"}
	}
	return checkNonNegative("r", r)
}

// ShellFP is the effectiveness P of one F shell (two shell passes, one tube
// pass), from the NTU of one shell and R. Errors: InvalidInputError (ntu1, r),
// NoValueError.
func ShellFP[T Float](ntu1, r T) (T, error) {
	if err := checkNtu1R(ntu1, r); err != nil {
		return 0, err
	}
	return value(counterP(ntu1, r))
}

// ShellFNtu1 is the NTU of one F shell from P and R.
// Errors: InvalidInputError (p, r), NoValueError (P at or above the largest value).
func ShellFNtu1[T Float](p, r T) (T, error) {
	if err := checkPR(p, r); err != nil {
		return 0, err
	}
	return counterNtuP(p, r)
}

// ShellFCorrectionFactor is the LMTD correction factor of the F shell, which is 1
// wherever P is reachable. Errors: InvalidInputError (p, r), NoValueError.
func ShellFCorrectionFactor[T Float](p, r T) (T, error) {
	if err := checkPR(p, r); err != nil {
		return 0, err
	}
	if _, err := counterNtuP(p, r); err != nil {
		return 0, err
	}
	return 1, nil
}
