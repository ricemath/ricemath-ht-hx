package hthx

type growth uint8

const (
	growNo growth = iota
	growUp
	growDown
)

func inside[T Float](a, b, target T) bool {
	return (a <= target && target <= b) || (b <= target && target <= a)
}

func solveNoValue() error { return &NoValueError{Reason: "no value of the branch gives the target"} }

// solveMonotone grows a bracket and refines it with at most 200 Illinois/bisection steps.
func solveMonotone[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (T, error) {
	p := [2]T{lo, hi}
	var v [2]T
	for i := range p {
		y, err := f(p[i])
		if err != nil {
			return 0, err
		}
		v[i] = y
	}
	for steps := 0; !inside(v[0], v[1], target); steps++ {
		if grow == growNo || steps >= 2200 {
			return 0, solveNoValue()
		}
		i, scale := 0, T(0.5)
		if grow == growUp {
			i, scale = 1, 2
		}
		p[1-i], v[1-i] = p[i], v[i]
		p[i] *= scale
		if (grow == growUp && !isFinite(p[1])) || (grow == growDown && p[0] == 0) {
			return 0, solveNoValue()
		}
		y, err := f(p[i])
		if err != nil {
			return 0, err
		}
		v[i] = y
	}
	for i := range p {
		if v[i] == target {
			return p[i], nil
		}
	}
	g := [2]T{v[0] - target, v[1] - target}
	w, negative, last := g, g[0] < 0, -1
	widths := [2]T{p[1] - p[0], p[1] - p[0]}
	close := func() bool { return p[1]-p[0] <= 2*epsilon[T]()*fmax(abs(p[0]), abs(p[1])) }
	for range 200 {
		width := p[1] - p[0]
		if close() {
			break
		}
		x := p[1] - T(w[1]*(width/(w[1]-w[0])))
		if x <= p[0] || x >= p[1] || width > 0.5*widths[0] {
			x = p[0] + T(width*0.5)
		}
		widths = [2]T{widths[1], width}
		if x <= p[0] || x >= p[1] {
			break
		}
		fx, err := f(x)
		if err != nil {
			return 0, err
		}
		if fx == target {
			return x, nil
		}
		gx, i := fx-target, 1
		if (gx < 0) == negative {
			i = 0
		}
		p[i], g[i], w[i] = x, gx, gx
		if last == i {
			w[1-i] *= 0.5
		}
		last = i
	}
	if close() || p[0]+T((p[1]-p[0])*0.5) <= p[0] {
		i := 1
		if abs(g[0]) <= abs(g[1]) {
			i = 0
		}
		return p[i], nil
	}
	return 0, &NoConvergenceError{Reason: "the bracketing solver reached its step limit"}
}
