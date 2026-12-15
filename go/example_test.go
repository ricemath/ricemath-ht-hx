package hthx_test

import (
	"errors"
	"fmt"

	hthx "ricemath.com/ht-hx"
)

func ExampleRate() {
	// docs:start
	hot, cold := 100.0, 20.0 // inlet temperatures, degrees C
	result, err := hthx.Rate(hthx.Counterflow(), hot, cold, 2.0, 3.0, 4.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("duty %.6f W, hot outlet %.6f C, cold outlet %.6f C\n", result.Duty, result.THotOut, result.TColdOut)
	// docs:end

	// Output:
	// duty 118.368050 W, hot outlet 40.815975 C, cold outlet 59.456017 C
}

func ExampleCrossflowCmaxMixedEffectiveness() {
	value, err := hthx.CrossflowCmaxMixedEffectiveness(0.0, 0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("crossflow Cmax mixed effectiveness: %.10g\n", value)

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
