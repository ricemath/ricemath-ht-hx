package hthx

import "math"

// Uncertain forms of the F, J, X and J2 shell functions. The derivatives follow
// src/uncertain_hx.rs: the same branches, the stable derivative of g, the
// implicit derivative of each inverse and the NTU ratio of the correction factors.

// shellGValue and shellGDeriv are g(x) = -expm1(-x) / x and its derivative.
func shellGValue(x float64) float64 {
	if x < 1e-8 {
		return 1 - x*0.5
	}
	return -math.Expm1(-x) / x
}

func shellGDeriv(x float64) float64 {
	if x >= 0.05 {
		return (math.Exp(-x)*(x+1) - 1) / (x * x)
	}
	// sum over k of (-1)^k k x^(k-1) / (k + 1)!
	s, xp, fact, sign := 0.0, 1.0, 2.0, -1.0
	for k := 1; k <= 10; k++ {
		s += sign * float64(k) * xp / fact
		xp *= x
		fact *= float64(k + 2)
		sign = -sign
	}
	return s
}

func shellGDual(x dual) dual { return x.chain(shellGValue(x.v), shellGDeriv(x.v)) }

func counterPDual(ntu, r dual) dual {
	one := kd(1, ntu)
	if r.v <= 1 {
		ng := ntu.mul(shellGDual(ntu.mul(one.sub(r))))
		return ng.div(one.add(r.mul(ng)))
	}
	ng := ntu.mul(shellGDual(ntu.mul(r.sub(one))))
	return ng.div(one.add(ng))
}

func parallelPDual(ntu, r dual) dual {
	one := kd(1, ntu)
	s := one.add(r)
	return ntu.mul(s).neg().expM1().neg().div(s)
}

func jPDual(ntu, r dual) dual {
	one := kd(1, ntu)
	rh := r.scale(0.5)
	pc := counterPDual(ntu, rh)
	pp := parallelPDual(ntu, rh)
	return pc.add(pp.mul(one.sub(rh.mul(pc)))).scale(0.5)
}

type dmat3 [3][3]dual

func dmatMul(a, b *dmat3, like dual) dmat3 {
	var c dmat3
	for i := range c {
		for j := range c[i] {
			s := kd(0, like)
			for k := range a[i] {
				s = s.add(a[i][k].mul(b[k][j]))
			}
			c[i][j] = s
		}
	}
	return c
}

func dexpm3(a *dmat3, like dual) dmat3 {
	norm := 0.0
	for _, row := range a {
		norm = math.Max(norm, math.Abs(row[0].v)+math.Abs(row[1].v)+math.Abs(row[2].v))
	}
	squarings, scale := 0, 1.0
	for norm*scale > 0.5 {
		scale *= 0.5
		squarings++
	}
	x := *a
	for i := range x {
		for j := range x[i] {
			x[i][j] = x[i][j].scale(scale)
		}
	}
	var ident dmat3
	for i := range ident {
		for j := range ident[i] {
			ident[i][j] = kd(0, like)
		}
		ident[i][i] = kd(1, like)
	}
	sum, term, k := ident, ident, 1.0
	for range 24 {
		term = dmatMul(&term, &x, like)
		for i := range term {
			for j := range term[i] {
				term[i][j] = term[i][j].scale(1 / k)
				sum[i][j] = sum[i][j].add(term[i][j])
			}
		}
		k++
	}
	for range squarings {
		sum = dmatMul(&sum, &sum, like)
	}
	return sum
}

func j2PDual(ntu, r dual) dual {
	z := kd(0, ntu)
	a := ntu.mul(r).scale(0.5)
	h := a.scale(0.5)
	nh := ntu.scale(0.5)
	ma := dexpm3(&dmat3{{h, z, h.neg()}, {z, h.neg(), h}, {nh, nh, ntu.neg()}}, ntu)
	mb := dexpm3(&dmat3{{h.neg(), z, h}, {z, h, h.neg()}, {nh, nh, ntu.neg()}}, ntu)
	a11, a12, b1 := ma[0][0], ma[0][1], ma[0][2].neg()
	a21, a22, b2 := mb[1][0].sub(mb[0][0]), mb[1][1].sub(mb[0][1]), mb[0][2].sub(mb[1][2])
	det := a11.mul(a22).sub(a12.mul(a21))
	t1 := b1.mul(a22).sub(a12.mul(b2)).div(det)
	t2 := a11.mul(b2).sub(a21.mul(b1)).div(det)
	sa := ma[2][0].mul(t1).add(ma[2][1].mul(t2)).add(ma[2][2])
	sb := mb[2][0].mul(t1).add(mb[2][1].mul(t2)).add(mb[2][2])
	return kd(1, ntu).sub(sa.add(sb).scale(0.5))
}

// shellPhi is -ln(1 - z) / z and its derivative.
func shellPhi(z float64) (phi, dphi float64) {
	if math.Abs(z) < 1e-3 {
		f, d, zp := 0.0, 0.0, 1.0
		for k := 0; k <= 7; k++ {
			f += zp / float64(k+1)
			d += float64(k+1) * zp / float64(k+2)
			zp *= z
		}
		return f, d
	}
	f := -math.Log1p(-z) / z
	return f, (1/(1-z) - f) / z
}

// fNtuGrad is the value and the gradient (p, r) of the single-shell NTU.
func fNtuGrad(p, r float64) (ntu float64, grad [2]float64) {
	den := 1 - r*p
	u := p / den
	d := 1 - r
	f, fp := shellPhi(d * u)
	up, ur := 1/(den*den), p*p/(den*den)
	return u * f, [2]float64{f*up + u*fp*d*up, f*ur + u*fp*(d*ur-u)}
}

func unmixedNtuGrad(e, c float64) (ntu float64, grad [2]float64, err error) {
	n, err := CrossflowUnmixedNtu(e, c)
	if err != nil {
		return 0, [2]float64{}, err
	}
	g, err := effectivenessGradient(n, c)
	if err != nil {
		return 0, [2]float64{}, err
	}
	ig := implicitGradient(g)
	return n, [2]float64{ig[0], ig[1]}, nil
}

func xPGrad(ntu1, r float64) ([]float64, error) {
	if r <= 1 {
		return effectivenessGradient(ntu1, r)
	}
	n, c := ntu1*r, 1/r
	e, err := effectivenessGradient(n, c)
	if err != nil {
		return nil, err
	}
	v, err := CrossflowUnmixedEffectiveness(n, c)
	if err != nil {
		return nil, err
	}
	return []float64{e[0], (e[0]*ntu1-e[1]/(r*r))/r - v/(r*r)}, nil
}

func xNtuGrad(p, r float64) (ntu float64, grad [2]float64, err error) {
	if r <= 1 {
		return unmixedNtuGrad(p, r)
	}
	n, g, err := unmixedNtuGrad(p*r, 1/r)
	if err != nil {
		return 0, g, err
	}
	return n / r, [2]float64{g[0], (g[0]*p-g[1]/(r*r))/r - n/(r*r)}, nil
}

func jNtuGrad(p, r float64) (ntu float64, grad [2]float64, err error) {
	x, err := ShellJNtu1(p, r)
	if err != nil {
		return 0, [2]float64{}, err
	}
	d := seed([]float64{x, r})
	g := implicitGradient(jPDual(d[0], d[1]).d)
	return x, [2]float64{g[0], g[1]}, nil
}

func j2NtuGrad(p, r float64) (ntu float64, grad [2]float64, err error) {
	x, err := ShellJ2Ntu1(p, r)
	if err != nil {
		return 0, [2]float64{}, err
	}
	d := seed([]float64{x, r})
	g := implicitGradient(j2PDual(d[0], d[1]).d)
	return x, [2]float64{g[0], g[1]}, nil
}

type shellNtuGradFn func(p, r float64) (float64, [2]float64, error)

func ratioGrad(p, r float64, other shellNtuGradFn) ([]float64, error) {
	if _, err := counterNtuP(p, r); err != nil {
		return nil, err
	}
	if p <= 0 {
		// F = 1 for every r, and the slope in p is 0 (both NTU series start x + (1 + r) x^2 / 2).
		return []float64{0, 0}, nil
	}
	nf, gf := fNtuGrad(p, r)
	n, g, err := other(p, r)
	if err != nil {
		return nil, err
	}
	k := n * n
	return []float64{(gf[0]*n - nf*g[0]) / k, (gf[1]*n - nf*g[1]) / k}, nil
}

func ratioGradFn(other shellNtuGradFn) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) { return ratioGrad(v[0], v[1], other) }
}

func ntuGradFn(f shellNtuGradFn) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) {
		_, g, err := f(v[0], v[1])
		return g[:], err
	}
}

func dualGradFn(f func(a, b dual) dual) func(v []float64) ([]float64, error) {
	return func(v []float64) ([]float64, error) {
		d := seed(v)
		return f(d[0], d[1]).d, nil
	}
}

func fNtuGradFn(v []float64) ([]float64, error) {
	if _, err := counterNtuP(v[0], v[1]); err != nil {
		return nil, err
	}
	_, g := fNtuGrad(v[0], v[1])
	return g[:], nil
}

func fCorrectionGrad(v []float64) ([]float64, error) {
	if _, err := counterNtuP(v[0], v[1]); err != nil {
		return nil, err
	}
	return []float64{0, 0}, nil
}

func toF64s[T Float](v []T) []float64 {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out
}

var (
	limNtu1R = func([]float64) []limit { return []limit{{"ntu1", 0, math.Inf(1)}, {"r", 0, math.Inf(1)}} }
	limPRAll = func([]float64) []limit { return []limit{{"p", 0, 1}, {"r", 0, math.Inf(1)}} }
	limPRJ   = func(v []float64) []limit { return []limit{{"p", 0, jPmax(v[1])}, {"r", 0, math.Inf(1)}} }
	limPRX   = func(v []float64) []limit {
		hi := 1.0
		if v[1] > 1 {
			hi = 1 / v[1]
		}
		return []limit{{"p", 0, hi}, {"r", 0, math.Inf(1)}}
	}
	limJ2 = func(v []float64) []limit {
		return []limit{{"ntu1", 0, math.Min(j2NtuMax, j2StiffMax/(1+v[1]))}, {"r", 0, math.Inf(1)}}
	}
	limPRJ2 = func(v []float64) []limit {
		hi := 1.0
		if !math.IsInf(v[1], 0) && !math.IsNaN(v[1]) && v[1] >= 0 {
			_, hi = j2Peak(v[1])
		}
		return []limit{{"p", 0, hi}, {"r", 0, math.Inf(1)}}
	}
)

// shellPropagate runs the shared engine for a shell function of two real inputs
// and adds the near_limit warning of the seam at r = seam (no seam when seam < 0).
func shellPropagate[T Float](plain func(a, b T) (T, error), grad func(v []float64) ([]float64, error),
	lims func([]float64) []limit, seam float64, values, stdDevs []T, corr [][]T, strict bool,
) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	res, err := pairPropagate(plain, grad, values, stdDevs, corr, lims(toF64s(values)), strict)
	if err == nil && seam >= 0 {
		applyChecks(&res, values, stdDevs, corr, []check{{coef: []float64{0, 1}, offset: -seam, name: "r", seam: true}})
	}
	return res, err
}

func shellU[T Float](plain func(a, b T) (T, error), grad func(v []float64) ([]float64, error),
	lims func([]float64) []limit, seam float64, a, b Measured[T],
) (Result[T], error) {
	v, s := splitMeasured(a, b)
	r, err := shellPropagate(plain, grad, lims, seam, v, s, nil, false)
	return propagateU(r, err)
}

// ShellFPPropagate is the slice form of ShellFP (ntu1, r).
func ShellFPPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellFP[T], dualGradFn(counterPDual), limNtu1R, 1, values, stdDevs, corr, true)
}

// ShellFPU takes one Measured for each input.
func ShellFPU[T Float](ntu1, r Measured[T]) (Result[T], error) {
	return shellU(ShellFP[T], dualGradFn(counterPDual), limNtu1R, 1, ntu1, r)
}

// ShellFNtu1Propagate is the slice form of ShellFNtu1 (p, r).
func ShellFNtu1Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellFNtu1[T], fNtuGradFn, limPRAll, 1, values, stdDevs, corr, true)
}

// ShellFNtu1U takes one Measured for each input.
func ShellFNtu1U[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellFNtu1[T], fNtuGradFn, limPRAll, 1, p, r)
}

// ShellFCorrectionFactorPropagate is the slice form of ShellFCorrectionFactor (p, r).
func ShellFCorrectionFactorPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellFCorrectionFactor[T], fCorrectionGrad, limPRAll, -1, values, stdDevs, corr, true)
}

// ShellFCorrectionFactorU takes one Measured for each input.
func ShellFCorrectionFactorU[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellFCorrectionFactor[T], fCorrectionGrad, limPRAll, -1, p, r)
}

// ShellJPPropagate is the slice form of ShellJP (ntu1, r).
func ShellJPPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellJP[T], dualGradFn(jPDual), limNtu1R, 2, values, stdDevs, corr, true)
}

// ShellJPU takes one Measured for each input.
func ShellJPU[T Float](ntu1, r Measured[T]) (Result[T], error) {
	return shellU(ShellJP[T], dualGradFn(jPDual), limNtu1R, 2, ntu1, r)
}

// ShellJNtu1Propagate is the slice form of ShellJNtu1 (p, r).
func ShellJNtu1Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellJNtu1[T], ntuGradFn(jNtuGrad), limPRJ, 2, values, stdDevs, corr, true)
}

// ShellJNtu1U takes one Measured for each input.
func ShellJNtu1U[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellJNtu1[T], ntuGradFn(jNtuGrad), limPRJ, 2, p, r)
}

// ShellJCorrectionFactorPropagate is the slice form of ShellJCorrectionFactor (p, r).
func ShellJCorrectionFactorPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellJCorrectionFactor[T], ratioGradFn(jNtuGrad), limPRJ, 2, values, stdDevs, corr, true)
}

// ShellJCorrectionFactorU takes one Measured for each input.
func ShellJCorrectionFactorU[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellJCorrectionFactor[T], ratioGradFn(jNtuGrad), limPRJ, 2, p, r)
}

func xPGradFn(v []float64) ([]float64, error) { return xPGrad(v[0], v[1]) }

// ShellXPPropagate is the slice form of ShellXP (ntu1, r).
func ShellXPPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellXP[T], xPGradFn, limNtu1R, 1, values, stdDevs, corr, true)
}

// ShellXPU takes one Measured for each input.
func ShellXPU[T Float](ntu1, r Measured[T]) (Result[T], error) {
	return shellU(ShellXP[T], xPGradFn, limNtu1R, 1, ntu1, r)
}

// ShellXNtu1Propagate is the slice form of ShellXNtu1 (p, r).
func ShellXNtu1Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellXNtu1[T], ntuGradFn(xNtuGrad), limPRX, 1, values, stdDevs, corr, true)
}

// ShellXNtu1U takes one Measured for each input.
func ShellXNtu1U[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellXNtu1[T], ntuGradFn(xNtuGrad), limPRX, 1, p, r)
}

// ShellXCorrectionFactorPropagate is the slice form of ShellXCorrectionFactor (p, r).
func ShellXCorrectionFactorPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellXCorrectionFactor[T], ratioGradFn(xNtuGrad), limPRX, 1, values, stdDevs, corr, true)
}

// ShellXCorrectionFactorU takes one Measured for each input.
func ShellXCorrectionFactorU[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellXCorrectionFactor[T], ratioGradFn(xNtuGrad), limPRX, 1, p, r)
}

// ShellJ2PPropagate is the slice form of ShellJ2P (ntu1, r).
func ShellJ2PPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellJ2P[T], dualGradFn(j2PDual), limJ2, -1, values, stdDevs, corr, true)
}

// ShellJ2PU takes one Measured for each input.
func ShellJ2PU[T Float](ntu1, r Measured[T]) (Result[T], error) {
	return shellU(ShellJ2P[T], dualGradFn(j2PDual), limJ2, -1, ntu1, r)
}

// ShellJ2Ntu1Propagate is the slice form of ShellJ2Ntu1 (p, r).
func ShellJ2Ntu1Propagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellJ2Ntu1[T], ntuGradFn(j2NtuGrad), limPRJ2, -1, values, stdDevs, corr, true)
}

// ShellJ2Ntu1U takes one Measured for each input.
func ShellJ2Ntu1U[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellJ2Ntu1[T], ntuGradFn(j2NtuGrad), limPRJ2, -1, p, r)
}

// ShellJ2CorrectionFactorPropagate is the slice form of ShellJ2CorrectionFactor (p, r).
func ShellJ2CorrectionFactorPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	return shellPropagate(ShellJ2CorrectionFactor[T], ratioGradFn(j2NtuGrad), limPRJ2, -1, values, stdDevs, corr, true)
}

// ShellJ2CorrectionFactorU takes one Measured for each input.
func ShellJ2CorrectionFactorU[T Float](p, r Measured[T]) (Result[T], error) {
	return shellU(ShellJ2CorrectionFactor[T], ratioGradFn(j2NtuGrad), limPRJ2, -1, p, r)
}
