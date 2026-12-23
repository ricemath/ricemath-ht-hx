package hthx

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a measured number: a value and its standard deviation, in the
// unit of the value. A StdDev of 0 is an exact input. The value is not checked
// here: the function that receives it checks its range, as the plain call does.
type Measured[T Float] struct {
	Value  T
	StdDev T
}

// Exact returns a Measured with StdDev 0.
func Exact[T Float](v T) Measured[T] { return Measured[T]{Value: v} }

// Result is an uncertain result. Value has the bits of the plain result.
// Gradient holds the partial derivative for each input in the order of the
// plain function (only the Propagate forms fill it). Warning is empty when
// there is none. Err is the error of the call; the U and Propagate forms also
// return it.
type Result[T Float] struct {
	Value    T
	StdDev   T
	Gradient []T
	Warning  string
	Err      error
}

// String shows the value, the standard deviation and the warning.
func (r Result[T]) String() string {
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != "" {
		s += " (warning: " + r.Warning + ")"
	}
	if r.Err != nil {
		s += " (error: " + r.Err.Error() + ")"
	}
	return s
}

// Error categories of the uncertain calls; they match UncertainError in Rust.
var (
	ErrBadStdDev      = errors.New("bad std_dev")
	ErrBadCorrelation = errors.New("bad correlation")
	ErrUnavailable    = errors.New("unavailable")
)

// BadStdDevError reports a std_dev that is negative, infinite or NaN. Input is
// the name of the input.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is ErrBadStdDev.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError reports a correlation matrix that is not symmetric, has a
// diagonal other than 1 or is not positive semidefinite.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is ErrBadCorrelation.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// UnavailableError reports a result that has no correct standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is ErrUnavailable.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// limit is the range of an input: name, smallest and largest value.
type limit struct {
	name   string
	lo, hi float64
}

// dual is a value with its partial derivatives (forward mode, in float64).
type dual struct {
	v float64
	d []float64
}

func dualConst(v float64, n int) dual { return dual{v: v, d: make([]float64, n)} }

func dualVar(v float64, i, n int) dual {
	x := dualConst(v, n)
	x.d[i] = 1
	return x
}

func (a dual) zip(b dual, v, p, q float64) dual {
	d := make([]float64, len(a.d))
	for k := range d {
		d[k] = p*a.d[k] + q*b.d[k]
	}
	return dual{v: v, d: d}
}

func (a dual) add(b dual) dual { return a.zip(b, a.v+b.v, 1, 1) }
func (a dual) mul(b dual) dual { return a.zip(b, a.v*b.v, b.v, a.v) }
func (a dual) div(b dual) dual {
	q := a.v / b.v
	return a.zip(b, q, 1/b.v, -q/b.v)
}

func (a dual) chain(v, slope float64) dual {
	d := make([]float64, len(a.d))
	for k := range d {
		d[k] = slope * a.d[k]
	}
	return dual{v: v, d: d}
}
func (a dual) neg() dual   { return a.chain(-a.v, -1) }
func (a dual) expM1() dual { return a.chain(math.Expm1(a.v), math.Exp(a.v)) }

// seed returns the inputs as dual variables.
func seed(v []float64) []dual {
	out := make([]dual, len(v))
	for i := range v {
		out[i] = dualVar(v[i], i, len(v))
	}
	return out
}

func checkCorrelation[T Float](r [][]T, n int) ([][]float64, error) {
	if len(r) != n {
		return nil, &BadCorrelationError{Reason: "has the wrong size"}
	}
	m := make([][]float64, n)
	for i := range m {
		if len(r[i]) != n {
			return nil, &BadCorrelationError{Reason: "has the wrong size"}
		}
		m[i] = make([]float64, n)
		for j := range m[i] {
			m[i][j] = float64(r[i][j])
			if math.IsNaN(m[i][j]) || math.IsInf(m[i][j], 0) {
				return nil, &BadCorrelationError{Reason: "has a value that is infinite or NaN"}
			}
		}
	}
	for i := 0; i < n; i++ {
		if m[i][i] != 1 {
			return nil, &BadCorrelationError{Reason: "has a diagonal other than 1"}
		}
		for j := 0; j < i; j++ {
			if m[i][j] != m[j][i] {
				return nil, &BadCorrelationError{Reason: "is not symmetric"}
			}
		}
	}
	const tol = 1e-12
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for i := 0; i < n; i++ {
		for j := 0; j <= i; j++ {
			s := m[i][j]
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k]
			}
			switch {
			case i == j:
				if s < -tol {
					return nil, &BadCorrelationError{Reason: "is not positive semidefinite"}
				}
				if s > 0 {
					l[i][i] = math.Sqrt(s)
				}
			case l[j][j] > tol:
				l[i][j] = s / l[j][j]
			case math.Abs(s) > math.Sqrt(tol):
				return nil, &BadCorrelationError{Reason: "is not positive semidefinite"}
			}
		}
	}
	return m, nil
}

// propagate runs the plain function for the value and the dual formula for the
// gradient, then applies: variance = sum g[i] g[j] u[i] u[j] r[i][j]. strict
// makes a gradient that is not finite an error also for an exact input.
func propagate[T Float](plain func() (T, error), grad func([]float64) ([]float64, error),
	values, stdDevs []T, corr [][]T, limits []limit, strict bool,
) (Result[T], error) {
	n := len(values)
	fail := func(err error) (Result[T], error) { return Result[T]{Err: err}, err }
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
	val, err := plain()
	if err != nil {
		return fail(err)
	}
	v64 := make([]float64, n)
	u := make([]float64, n)
	for i := 0; i < n; i++ {
		v64[i] = float64(values[i])
		u[i] = float64(stdDevs[i])
	}
	g, err := grad(v64)
	if err != nil {
		return fail(err)
	}
	for i := 0; i < n; i++ {
		if (math.IsNaN(g[i]) || math.IsInf(g[i], 0)) && (strict || u[i] > 0) {
			return fail(&UnavailableError{Reason: limits[i].name})
		}
	}
	variance := outputVariance(g, u, r)
	sd := 0.0
	if variance > 0 {
		sd = math.Sqrt(variance)
	}
	if math.IsNaN(sd) || math.IsInf(sd, 0) {
		return fail(&UnavailableError{Reason: "the standard deviation is not finite"})
	}
	res := Result[T]{Value: val, StdDev: T(sd), Gradient: make([]T, n)}
	res.Warning = nearLimit(v64, u, limits)
	for i := 0; i < n; i++ {
		if !math.IsNaN(g[i]) && !math.IsInf(g[i], 0) {
			res.Gradient[i] = T(g[i])
		}
	}
	return res, nil
}

// outputVariance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]; r nil is the identity.
func outputVariance(g, u []float64, r [][]float64) float64 {
	variance := 0.0
	for i := range g {
		for j := range g {
			if u[i] == 0 || u[j] == 0 {
				continue
			}
			rij := 0.0
			switch {
			case r != nil:
				rij = r[i][j]
			case i == j:
				rij = 1
			}
			variance += g[i] * g[j] * u[i] * u[j] * rij
		}
	}
	return variance
}

// nearLimit names the first input whose nominal value +/- 2 standard deviations leaves its range.
func nearLimit(v, u []float64, limits []limit) string {
	for i := range v {
		if u[i] > 0 && (v[i]-2*u[i] < limits[i].lo || v[i]+2*u[i] > limits[i].hi) {
			return "near_limit: " + limits[i].name
		}
	}
	return ""
}

func splitMeasured[T Float](m ...Measured[T]) (v, s []T) {
	v = make([]T, len(m))
	s = make([]T, len(m))
	for i := range m {
		v[i], s[i] = m[i].Value, m[i].StdDev
	}
	return v, s
}

var (
	limNtu = limit{"ntu", 0, math.Inf(1)}
	limCr  = limit{"cr", 0, 1}
)

func checkLen[T Float](values, stdDevs []T, n int) error {
	if len(values) != n || len(stdDevs) != n {
		return &InvalidInputError{Name: "values", Reason: fmt.Sprintf("needs %d values and %d std_devs", n, n)}
	}
	return nil
}

// propagateU turns a Propagate result into a U result: no gradient.
func propagateU[T Float](r Result[T], err error) (Result[T], error) {
	r.Gradient = nil
	return r, err
}

// ParallelFlowEffectivenessPropagate is the slice form of
// ParallelFlowEffectiveness (ntu, cr) with an optional correlation matrix
// (nil is the identity). The gradient has one entry for each input.
func ParallelFlowEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 2); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return ParallelFlowEffectiveness(values[0], values[1]) },
		func(v []float64) ([]float64, error) {
			x := seed(v)
			s := dualConst(1, 2).add(x[1])
			e := x[0].mul(s).neg().expM1().neg().div(s)
			return e.d, nil
		}, values, stdDevs, corr, []limit{limNtu, limCr}, true)
}

// ParallelFlowEffectivenessU takes one Measured for each input of
// ParallelFlowEffectiveness, in the same order.
func ParallelFlowEffectivenessU[T Float](ntu, cr Measured[T]) (Result[T], error) {
	v, s := splitMeasured(ntu, cr)
	return propagateU(ParallelFlowEffectivenessPropagate(v, s, nil))
}

// PhaseChangeEffectivenessPropagate is the slice form of PhaseChangeEffectiveness (ntu).
func PhaseChangeEffectivenessPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error) {
	if err := checkLen(values, stdDevs, 1); err != nil {
		return Result[T]{Err: err}, err
	}
	return propagate(func() (T, error) { return PhaseChangeEffectiveness(values[0]) },
		func(v []float64) ([]float64, error) {
			return seed(v)[0].neg().expM1().neg().d, nil
		}, values, stdDevs, corr, []limit{limNtu}, true)
}

// PhaseChangeEffectivenessU takes one Measured for the input of PhaseChangeEffectiveness.
func PhaseChangeEffectivenessU[T Float](ntu Measured[T]) (Result[T], error) {
	v, s := splitMeasured(ntu)
	return propagateU(PhaseChangeEffectivenessPropagate(v, s, nil))
}
