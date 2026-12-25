package hthx

func jP[T Float](ntu1, r T) T {
	rh := T(r * 0.5)
	pc := counterP(ntu1, rh)
	pp := parallelP(ntu1, rh)
	return T(pc+T(pp*(1-T(rh*pc)))) * 0.5
}

func jPmax[T Float](r T) T {
	if r < 2 {
		return 2 / (2 + r)
	}
	return 1 / r
}

func jNtu1[T Float](p, r T) (T, error) {
	if p == 0 {
		return 0, nil
	}
	if p >= jPmax(r) {
		return 0, aboveLargest()
	}
	x, err := solveMonotone(func(x T) (T, error) { return jP(x, r), nil }, 0, 1, growUp, p)
	if err != nil {
		return 0, err
	}
	return value(x)
}

// ShellJP is the effectiveness P of one J shell (divided flow) from the NTU of
// one shell and R. Errors: InvalidInputError (ntu1, r), NoValueError.
func ShellJP[T Float](ntu1, r T) (T, error) {
	if err := checkNtu1R(ntu1, r); err != nil {
		return 0, err
	}
	return value(jP(ntu1, r))
}

// ShellJNtu1 is the NTU of one J shell from P and R.
// Errors: InvalidInputError (p, r), NoValueError (P at or above the largest value), NoConvergenceError.
func ShellJNtu1[T Float](p, r T) (T, error) {
	if err := checkPR(p, r); err != nil {
		return 0, err
	}
	return jNtu1(p, r)
}

// ratioCorrection is the counterflow NTU over the NTU of the shell at the same P and R.
func ratioCorrection[T Float](p, r T, ntu func(p, r T) (T, error)) (T, error) {
	if err := checkPR(p, r); err != nil {
		return 0, err
	}
	if p == 0 {
		return 1, nil
	}
	n, err := ntu(p, r)
	if err != nil {
		return 0, err
	}
	c, err := counterNtuP(p, r)
	if err != nil {
		return 0, err
	}
	return value(c / n)
}

// ShellJCorrectionFactor is the LMTD correction factor of the J shell.
// Errors as for ShellJNtu1.
func ShellJCorrectionFactor[T Float](p, r T) (T, error) { return ratioCorrection(p, r, jNtu1[T]) }

func xP[T Float](ntu1, r T) (T, error) {
	if r <= 1 {
		return CrossflowUnmixedEffectiveness(ntu1, r)
	}
	e, err := CrossflowUnmixedEffectiveness(T(ntu1*r), 1/r)
	if err != nil {
		return 0, err
	}
	return e / r, nil
}

func xNtu1[T Float](p, r T) (T, error) {
	if r <= 1 {
		return CrossflowUnmixedNtu(p, r)
	}
	if T(p*r) > 1 {
		return 0, aboveLargest()
	}
	n, err := CrossflowUnmixedNtu(T(p*r), 1/r)
	if err != nil {
		return 0, err
	}
	return n / r, nil
}

// ShellXP is the effectiveness P of one X shell (cross flow with the tube side
// unmixed) from the NTU of one shell and R. Errors: InvalidInputError, NoValueError.
func ShellXP[T Float](ntu1, r T) (T, error) {
	if err := checkNtu1R(ntu1, r); err != nil {
		return 0, err
	}
	return xP(ntu1, r)
}

// ShellXNtu1 is the NTU of one X shell from P and R.
// Errors: InvalidInputError, NoValueError (P above the largest value), NoConvergenceError.
func ShellXNtu1[T Float](p, r T) (T, error) {
	if err := checkPR(p, r); err != nil {
		return 0, err
	}
	return xNtu1(p, r)
}

// ShellXCorrectionFactor is the LMTD correction factor of the X shell.
func ShellXCorrectionFactor[T Float](p, r T) (T, error) { return ratioCorrection(p, r, xNtu1[T]) }

const (
	j2NtuMax   = 50.0
	j2StiffMax = 60.0
)

type mat3[T Float] [3][3]T

func matMul[T Float](a, b *mat3[T]) mat3[T] {
	var c mat3[T]
	for i := range c {
		for j := range c[i] {
			var s T
			for k := range a[i] {
				s += T(a[i][k] * b[k][j])
			}
			c[i][j] = s
		}
	}
	return c
}

func expm3[T Float](a *mat3[T]) mat3[T] {
	var norm T
	for _, row := range a {
		if s := abs(row[0]) + abs(row[1]) + abs(row[2]); s > norm {
			norm = s
		}
	}
	squarings, scale := 0, T(1)
	for T(norm*scale) > 0.5 {
		scale = T(scale * 0.5)
		squarings++
	}
	x := *a
	for i := range x {
		for j := range x[i] {
			x[i][j] = T(x[i][j] * scale)
		}
	}
	ident := mat3[T]{{1, 0, 0}, {0, 1, 0}, {0, 0, 1}}
	sum, term, k := ident, ident, T(1)
	for range 24 {
		term = matMul(&term, &x)
		for i := range term {
			for j := range term[i] {
				term[i][j] /= k
				sum[i][j] += term[i][j]
			}
		}
		k++
	}
	for range squarings {
		sum = matMul(&sum, &sum)
	}
	return sum
}

func j2P[T Float](ntu1, r T) T {
	a := T(T(ntu1*r) * 0.5)
	n := ntu1
	h := T(a * 0.5)
	nh := T(n * 0.5)
	ma := expm3(&mat3[T]{{h, 0, -h}, {0, -h, h}, {nh, nh, -n}})
	mb := expm3(&mat3[T]{{-h, 0, h}, {0, h, -h}, {nh, nh, -n}})
	a11, a12, b1 := ma[0][0], ma[0][1], -ma[0][2]
	a21, a22, b2 := mb[1][0]-mb[0][0], mb[1][1]-mb[0][1], mb[0][2]-mb[1][2]
	det := T(a11*a22) - T(a12*a21)
	t1 := (T(b1*a22) - T(a12*b2)) / det
	t2 := (T(a11*b2) - T(a21*b1)) / det
	sa := T(ma[2][0]*t1) + T(ma[2][1]*t2) + ma[2][2]
	sb := T(mb[2][0]*t1) + T(mb[2][1]*t2) + mb[2][2]
	return 1 - T(sa+sb)*0.5
}

func j2Check[T Float](ntu1, r T) error {
	if err := checkNtu1R(ntu1, r); err != nil {
		return err
	}
	if ntu1 > j2NtuMax {
		return &InvalidInputError{Name: "ntu1", Reason: "must be at most 50 for the J shell with two tube passes"}
	}
	if T(ntu1*(1+r)) > j2StiffMax {
		return &InvalidInputError{Name: "ntu1", Reason: "ntu1 (1 + r) must be at most 60 for the J shell with two tube passes"}
	}
	return nil
}

// j2Peak is the position and the value of the largest P of the J2 shell for r.
func j2Peak[T Float](r T) (pos, peak T) {
	g := T(0.6180339887498949)
	top := fmin(T(j2NtuMax), T(j2StiffMax)/(1+r))
	lo, hi := T(0), top
	x1 := hi - T(g*(hi-lo))
	x2 := lo + T(g*(hi-lo))
	f1, f2 := j2P(x1, r), j2P(x2, r)
	for range 80 {
		if f1 < f2 {
			lo, x1, f1 = x1, x2, f2
			x2 = lo + T(g*(hi-lo))
			f2 = j2P(x2, r)
		} else {
			hi, x2, f2 = x2, x1, f1
			x1 = hi - T(g*(hi-lo))
			f1 = j2P(x1, r)
		}
	}
	x := T(lo+hi) * 0.5
	return x, j2P(x, r)
}

func j2Ntu1[T Float](p, r T) (T, error) {
	if p == 0 {
		return 0, nil
	}
	xPeak, pPeak := j2Peak(r)
	if p >= pPeak {
		return 0, aboveLargest()
	}
	x, err := solveMonotone(func(x T) (T, error) { return j2P(x, r), nil }, 0, xPeak, growNo, p)
	if err != nil {
		return 0, err
	}
	return value(x)
}

// ShellJ2P is the effectiveness P of one J shell with two tube passes from the
// NTU of one shell and R. Errors: InvalidInputError (ntu1 at most 50 and
// ntu1 (1 + r) at most 60), NoValueError.
func ShellJ2P[T Float](ntu1, r T) (T, error) {
	if err := j2Check(ntu1, r); err != nil {
		return 0, err
	}
	return value(j2P(ntu1, r))
}

// ShellJ2Ntu1 is the NTU of one J2 shell from P and R, on the rising branch.
// Errors: InvalidInputError, NoValueError (P at or above the peak), NoConvergenceError.
func ShellJ2Ntu1[T Float](p, r T) (T, error) {
	if err := checkPR(p, r); err != nil {
		return 0, err
	}
	return j2Ntu1(p, r)
}

// ShellJ2CorrectionFactor is the LMTD correction factor of the J2 shell.
func ShellJ2CorrectionFactor[T Float](p, r T) (T, error) { return ratioCorrection(p, r, j2Ntu1[T]) }
