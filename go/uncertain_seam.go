package hthx

import (
	"fmt"
	"math"
)

// A seam is a place where the formula of a function changes. The quantity that
// decides the branch is linear in the inputs: q = coef . values + offset. The
// seam is near when |q| is at most 2 standard deviations of q.

// seamDef names a seam and gives the linear quantity that decides it.
type seamDef struct {
	name   string
	coef   []float64
	offset float64
}

// seamEval returns the values and the gradients of all outputs for one choice of
// sides: sides[k] is 0 for q < 0 and 1 for q >= 0 of seam k. Each side formula is
// extended across its seam, so it can run on the other side too.
type seamEval func(v []float64, sides []int) ([]float64, [][]float64, error)

const (
	seamNearSigma = 2.0
	seamCornerTol = 0.01
)

// seamModel is a function with seams.
type seamModel struct {
	seams []seamDef
	eval  seamEval
}

// seamOutcome is the result of seamResolve for one output.
type seamOutcome struct {
	stdDev   float64
	gradient []float64
	step     float64
	jump     bool
}

func covariance(u []float64, r [][]float64) [][]float64 {
	n := len(u)
	c := make([][]float64, n)
	for i := range c {
		c[i] = make([]float64, n)
		for j := range c[i] {
			switch {
			case r != nil:
				c[i][j] = u[i] * u[j] * r[i][j]
			case i == j:
				c[i][j] = u[i] * u[i]
			}
		}
	}
	return c
}

func quadForm(a []float64, c [][]float64, b []float64) float64 {
	s := 0.0
	for i := range a {
		for j := range b {
			s += a[i] * c[i][j] * b[j]
		}
	}
	return s
}

func sdOf(g []float64, c [][]float64) float64 {
	v := quadForm(g, c, g)
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

func (d seamDef) q(v []float64) float64 {
	x := d.offset
	for i, c := range d.coef {
		x += c * v[i]
	}
	return x
}

// project moves v to the seam d (q = 0) along the covariance direction.
func (d seamDef) project(v []float64, c [][]float64) []float64 {
	q := d.q(v)
	w := make([]float64, len(v))
	for i := range w {
		for j := range d.coef {
			w[i] += c[i][j] * d.coef[j]
		}
	}
	den := 0.0
	for i := range d.coef {
		den += d.coef[i] * w[i]
	}
	out := append([]float64(nil), v...)
	if den > 0 {
		for i := range out {
			out[i] -= w[i] * q / den
		}
	}
	return out
}

// seamResolve finds the outcome of each output at the nominal point v. near is
// the index of the first near seam, or -1 (and out nil) when no seam is near.
// The rule: s is the step of the output across the seam, u the largest std_dev
// of the full gradient of one side (over all combinations of sides of the near
// seams). A corner (s <= 0.01 u) gives std_dev = u + s and the gradient of the
// side of u times (u + s) / u. A larger s is a jump.
func (m seamModel) seamResolve(v, u []float64, r [][]float64) (out []seamOutcome, near int, err error) {
	c := covariance(u, r)
	base, nearSeams := m.nearSeams(v, c)
	if len(nearSeams) == 0 {
		return nil, -1, nil
	}
	near = nearSeams[0]
	var bestU, step []float64
	var bestG [][]float64
	for mask := 0; mask < 1<<len(nearSeams); mask++ {
		sides := append([]int(nil), base...)
		for b, k := range nearSeams {
			sides[k] = (mask >> b) & 1
		}
		vals, grads, e := m.eval(v, sides)
		if e != nil {
			return nil, near, e
		}
		if bestU == nil {
			n := len(vals)
			bestU, step, bestG = make([]float64, n), make([]float64, n), make([][]float64, n)
		}
		for o := range vals {
			if sd := sdOf(grads[o], c); sd >= bestU[o] || bestG[o] == nil {
				bestU[o], bestG[o] = sd, grads[o]
			}
		}
		for _, k := range nearSeams {
			m.stepAt(k, v, c, sides, step)
		}
	}
	out = make([]seamOutcome, len(bestU))
	for o := range out {
		out[o] = cornerOrJump(step[o], bestU[o], bestG[o])
	}
	return out, near, nil
}

// nearSeams gives the side of each seam at v and the indexes of the near seams.
func (m seamModel) nearSeams(v []float64, c [][]float64) (base, near []int) {
	base = make([]int, len(m.seams))
	for k, d := range m.seams {
		q := d.q(v)
		if q >= 0 {
			base[k] = 1
		}
		if sd := math.Sqrt(math.Max(quadForm(d.coef, c, d.coef), 0)); sd > 0 && math.Abs(q) <= seamNearSigma*sd {
			near = append(near, k)
		}
	}
	return base, near
}

// stepAt raises step[o] to the step of output o across seam k, measured on the
// seam, with the other seams on the sides given.
func (m seamModel) stepAt(k int, v []float64, c [][]float64, sides []int, step []float64) {
	w := m.seams[k].project(v, c)
	lo, hi := append([]int(nil), sides...), append([]int(nil), sides...)
	lo[k], hi[k] = 0, 1
	a, _, e1 := m.eval(w, lo)
	b, _, e2 := m.eval(w, hi)
	if e1 != nil || e2 != nil {
		for o := range step {
			step[o] = math.Inf(1)
		}
		return
	}
	for o := range a {
		if d := math.Abs(a[o] - b[o]); !(d <= step[o]) {
			step[o] = d
		}
	}
}

// cornerOrJump applies the rule: s <= 0.01 u is a corner.
func cornerOrJump(s, u float64, g []float64) seamOutcome {
	o := seamOutcome{step: s}
	if math.IsNaN(s) || math.IsInf(s, 0) || s > seamCornerTol*u {
		o.jump = true
		return o
	}
	k := 1.0
	if u > 0 {
		k = (u + s) / u
	}
	o.gradient = make([]float64, len(g))
	for i := range g {
		o.gradient[i] = g[i] * k
	}
	o.stdDev = u + s
	return o
}

// seamPropagateN is the multi-output core. plain gives the plain values (they
// keep the bits of the plain result). Only a seam that is near changes the
// result. An output that jumps has NaN and an Err; the call returns an error
// only when no output is left.
func seamPropagateN[T Float](plain func() ([]T, error), m seamModel,
	values, stdDevs []T, corr [][]T, limits []limit,
) ([]Result[T], error) {
	n := len(values)
	fail := func(err error) ([]Result[T], error) { return []Result[T]{{Err: err}}, err }
	for i := 0; i < n; i++ {
		if !isFinite(stdDevs[i]) || stdDevs[i] < 0 {
			return fail(&BadStdDevError{Input: limits[i].name})
		}
	}
	var r [][]float64
	if corr != nil {
		var err error
		if r, err = checkCorrelation(corr, n); err != nil {
			return fail(err)
		}
	}
	vals, err := plain()
	if err != nil {
		return fail(err)
	}
	v64, u := make([]float64, n), make([]float64, n)
	for i := range v64 {
		v64[i], u[i] = float64(values[i]), float64(stdDevs[i])
	}
	outs, near, err := m.seamResolve(v64, u, r)
	if err != nil {
		return fail(err)
	}
	if outs == nil { // no seam near: the side of the nominal point
		sides := make([]int, len(m.seams))
		for k, d := range m.seams {
			if d.q(v64) >= 0 {
				sides[k] = 1
			}
		}
		_, grads, err := m.eval(v64, sides)
		if err != nil {
			return fail(err)
		}
		c := covariance(u, r)
		outs = make([]seamOutcome, len(grads))
		for o, g := range grads {
			outs[o] = seamOutcome{gradient: g, stdDev: sdOf(g, c)}
		}
	}
	return seamResults(m, vals, outs, near, v64, u, limits)
}

// seamResults builds the result of each output from its outcome.
func seamResults[T Float](m seamModel, vals []T, outs []seamOutcome, near int, v64, u []float64, limits []limit) ([]Result[T], error) {
	n := len(v64)
	res := make([]Result[T], len(vals))
	left := 0
	for o := range res {
		res[o] = Result[T]{Value: vals[o]}
		oc := outs[o]
		if oc.jump {
			res[o].Value, res[o].StdDev = T(math.NaN()), T(math.NaN())
			res[o].Err = &UnavailableError{Reason: fmt.Sprintf("seam `%s`: the step %g of the output is larger than 0.01 of its std_dev", m.seams[near].name, oc.step)}
			continue
		}
		bad := math.IsNaN(oc.stdDev) || math.IsInf(oc.stdDev, 0)
		for i, g := range oc.gradient {
			if (math.IsNaN(g) || math.IsInf(g, 0)) && u[i] > 0 {
				bad = true
			}
		}
		if bad {
			res[o].Value, res[o].StdDev = T(math.NaN()), T(math.NaN())
			res[o].Err = &UnavailableError{Reason: "the standard deviation is not finite"}
			continue
		}
		left++
		res[o].StdDev = T(oc.stdDev)
		res[o].Gradient = make([]T, n)
		for i, g := range oc.gradient {
			if !math.IsNaN(g) && !math.IsInf(g, 0) {
				res[o].Gradient[i] = T(g)
			}
		}
		if near >= 0 {
			res[o].Warning = "near_limit: " + m.seams[near].name
		} else {
			res[o].Warning = nearLimit(v64, u, limits)
		}
	}
	if left == 0 {
		return res, res[0].Err
	}
	return res, nil
}

// seamPropagate is the single-output form of seamPropagateN.
func seamPropagate[T Float](plain func() (T, error), m seamModel, values, stdDevs []T,
	corr [][]T, limits []limit,
) (Result[T], error) {
	res, err := seamPropagateN(func() ([]T, error) {
		v, e := plain()
		return []T{v}, e
	}, m, values, stdDevs, corr, limits)
	return res[0], err
}
