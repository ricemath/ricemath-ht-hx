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

type bracket[T Float] struct{ x, y [2]T }

func solveBracket[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (bracket[T], error) {
	b := bracket[T]{x: [2]T{lo, hi}}
	for i := range 2 {
		y, err := f(b.x[i])
		if err != nil {
			return b, err
		}
		b.y[i] = y
	}
	for steps := 0; !inside(b.y[0], b.y[1], target); steps++ {
		if grow == growNo || steps >= 2200 {
			return b, noBranchValue()
		}
		i, factor := 1, T(2)
		if grow == growDown {
			i, factor = 0, 0.5
		}
		b.x[1-i], b.y[1-i] = b.x[i], b.y[i]
		b.x[i] *= factor
		if !isFinite(b.x[1]) || b.x[0] == 0 {
			return b, noBranchValue()
		}
		y, err := f(b.x[i])
		if err != nil {
			return b, err
		}
		b.y[i] = y
	}
	return b, nil
}

func noBranchValue() error        { return &NoValueError{Reason: "no value of the branch gives the target"} }
func (b bracket[T]) width() T     { return b.x[1] - b.x[0] }
func (b bracket[T]) narrow() bool { return b.width() <= 2*epsilon[T]()*fmax(abs(b.x[0]), abs(b.x[1])) }

// solveMonotone grows a bracket, then takes at most 200 Illinois/bisection steps.
func solveMonotone[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (T, error) {
	b, err := solveBracket(f, lo, hi, grow, target)
	if err != nil {
		return 0, err
	}
	for i := range 2 {
		if b.y[i] == target {
			return b.x[i], nil
		}
	}
	g := [2]T{b.y[0] - target, b.y[1] - target}
	w, negative, last := g, g[0] < 0, -1
	widths := [2]T{b.width(), b.width()}
	for range 200 {
		width := b.width()
		if b.narrow() {
			break
		}
		x := b.x[1] - T(w[1]*(width/(w[1]-w[0])))
		if x <= b.x[0] || x >= b.x[1] || width > 0.5*widths[0] {
			x = b.x[0] + T(width*0.5)
		}
		widths = [2]T{widths[1], width}
		if x <= b.x[0] || x >= b.x[1] {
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
		b.x[i], g[i], w[i] = x, gx, gx
		if last == i {
			w[1-i] *= 0.5
		}
		last = i
	}
	if b.narrow() || b.x[0]+T(b.width()*0.5) <= b.x[0] {
		if abs(g[0]) <= abs(g[1]) {
			return b.x[0], nil
		}
		return b.x[1], nil
	}
	return 0, &NoConvergenceError{Reason: "the bracketing solver reached its step limit"}
}
