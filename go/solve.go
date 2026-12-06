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

func solveBracket[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (lower, upper, fl, fh T, err error) {
	fl, err = f(lo)
	if err != nil {
		return lo, hi, fl, 0, err
	}
	fh, err = f(hi)
	for steps := 0; err == nil && !inside(fl, fh, target); steps++ {
		if grow == growNo || steps >= 2200 {
			return lo, hi, fl, fh, &NoValueError{Reason: "no value of the branch gives the target"}
		}
		if grow == growUp {
			lo, fl, hi = hi, fh, hi*2
			if !isFinite(hi) {
				return lo, hi, fl, fh, &NoValueError{Reason: "no value of the branch gives the target"}
			}
			fh, err = f(hi)
		} else {
			hi, fh, lo = lo, fl, lo*0.5
			if lo == 0 {
				return lo, hi, fl, fh, &NoValueError{Reason: "no value of the branch gives the target"}
			}
			fl, err = f(lo)
		}
	}
	return lo, hi, fl, fh, err
}

// solveMonotone grows a bracket, then takes at most 200 Illinois/bisection steps.
func solveMonotone[T Float](f func(T) (T, error), lo, hi T, grow growth, target T) (T, error) {
	lo, hi, fl, fh, err := solveBracket(f, lo, hi, grow, target)
	if err != nil {
		return 0, err
	}
	if fl == target {
		return lo, nil
	}
	if fh == target {
		return hi, nil
	}
	gl, gh := fl-target, fh-target
	wl, wh := gl, gh
	negative, last := gl < 0, 0
	widths := [2]T{hi - lo, hi - lo}
	for range 200 {
		width := hi - lo
		if width <= 2*epsilon[T]()*fmax(abs(lo), abs(hi)) {
			break
		}
		x := hi - T(wh*(width/(wh-wl)))
		if x <= lo || x >= hi || width > 0.5*widths[0] {
			x = lo + T(width*0.5)
		}
		widths = [2]T{widths[1], width}
		if x <= lo || x >= hi {
			break
		}
		fx, e := f(x)
		if e != nil {
			return 0, e
		}
		if fx == target {
			return x, nil
		}
		gx := fx - target
		if (gx < 0) == negative {
			lo, gl, wl = x, gx, gx
			if last == -1 {
				wh *= 0.5
			}
			last = -1
		} else {
			hi, gh, wh = x, gx, gx
			if last == 1 {
				wl *= 0.5
			}
			last = 1
		}
		if hi-lo <= 2*epsilon[T]()*fmax(abs(lo), abs(hi)) {
			break
		}
	}
	if hi-lo <= 2*epsilon[T]()*fmax(abs(lo), abs(hi)) || lo+T((hi-lo)*0.5) <= lo {
		if abs(gl) <= abs(gh) {
			return lo, nil
		}
		return hi, nil
	}
	return 0, &NoConvergenceError{Reason: "the bracketing solver reached its step limit"}
}
