package hthx_test

import (
	"errors"
	"fmt"

	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
)

func ExampleCrossflowCmaxMixedEffectiveness() {
	// docs:start
	value, err := hthx.CrossflowCmaxMixedEffectiveness(0.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("crossflow Cmax mixed effectiveness: %.10g\n", value)
	// docs:end

	// Output:
	// crossflow Cmax mixed effectiveness: 0
}

func ExampleCrossflowUnmixedEffectiveness() {
	value, err := hthx.CrossflowUnmixedEffectiveness(0.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("crossflow unmixed effectiveness: %.10g\n", value)
	// Output:
	// crossflow unmixed effectiveness: 0
}

func ExampleShellTubeCorrectionFactor() {
	value, err := hthx.ShellTubeCorrectionFactor(0.0, 0.0, 1)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("shell tube correction factor: %.10g\n", value)
	// Output:
	// shell tube correction factor: 1
}

func ExampleShellTubeEffectiveness() {
	value, err := hthx.ShellTubeEffectiveness(0.0, 0.0, 1)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("shell tube effectiveness: %.10g\n", value)
	// Output:
	// shell tube effectiveness: 0
}

func Example_errors() {
	// docs:start
	_, err := hthx.CounterflowEffectiveness(-1.0, 0.5)
	fmt.Printf("invalid input: %t\n", errors.Is(err, hthx.ErrInvalidInput))
	var detail *hthx.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: ntu; reason: must be finite and at least 0
	// error: invalid input ntu: must be finite and at least 0
}
