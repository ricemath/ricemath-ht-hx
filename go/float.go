package hthx

import "math"

// Abs and the comparisons are exact, and Sqrt is correctly rounded, including
// float32 conversion: these agree with Rust libm. The exponential and logarithm
// wrappers use Go math algorithms rather than Rust libm; float32 inputs are
// evaluated in float64 and then rounded. Agreement is within fixture tolerances,
// not a promise of identical bits for those transcendental functions.
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }

// expM1 implements the Rust exp_m1 operation.
func expM1[T Float](x T) T { return T(math.Expm1(float64(x))) }
func ln[T Float](x T) T    { return T(math.Log(float64(x))) }

// ln1p implements the Rust ln_1p operation.
func ln1p[T Float](x T) T        { return T(math.Log1p(float64(x))) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func isFinite[T Float](x T) bool { return !isNaN(x) && !math.IsInf(float64(x), 0) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func checkNtu[T Float](ntu T) error { return checkNonNegative("ntu", ntu) }
func checkCapacityRatio[T Float](cr T) error {
	if isFinite(cr) && cr >= 0 && cr <= 1 {
		return nil
	}
	return &InvalidInputError{Name: "cr", Reason: "must be finite, at least 0 and at most 1"}
}

func checkEffectiveness[T Float](effectiveness T) error {
	if isFinite(effectiveness) && effectiveness >= 0 && effectiveness <= 1 {
		return nil
	}
	return &InvalidInputError{Name: "effectiveness", Reason: "must be finite, at least 0 and at most 1"}
}

func checkShellPasses(shellPasses uint32) error {
	if shellPasses >= 1 {
		return nil
	}
	return &InvalidInputError{Name: "shell_passes", Reason: "must be at least 1"}
}

func checkFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite"}
}

func checkNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and at least 0"}
}

func checkPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite and greater than 0"}
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{Reason: "the result is not a finite value of the type"}
}

func aboveLargest() error {
	return &NoValueError{Reason: "the effectiveness is at or above the largest value of the arrangement"}
}
