package hthx_test

import (
	"errors"
	"fmt"

	hthx "ricemath.com/ht-hx"
)

func ExampleCounterflowEffectiveness_plain() {
	// docs:start plain-uncertain
	value, err := hthx.CounterflowEffectiveness(2.0, 0.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("effectiveness %.6f\n", value)
	// docs:end

	// Output:
	// effectiveness 0.774600
}

func ExampleCounterflowEffectivenessU() {
	// docs:start uncertain
	ntu := hthx.Measured[float64]{Value: 2.0, StdDev: 0.02}
	cr := hthx.Measured[float64]{Value: 0.5, StdDev: 0.01}
	result, err := hthx.CounterflowEffectivenessU(ntu, cr)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("effectiveness %.6f +/- %.6f\n", result.Value, result.StdDev)
	// docs:end

	// Output:
	// effectiveness 0.774600 +/- 0.003429
}

func ExampleParallelFlowEffectivenessU() {
	// docs:start near-limit
	ntu := hthx.Measured[float64]{Value: 1.0, StdDev: 0.1}
	cr := hthx.Measured[float64]{Value: 0.9, StdDev: 0.06}
	result, err := hthx.ParallelFlowEffectivenessU(ntu, cr)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("warning set: %t\n", result.Warning != "")
	fmt.Println(result.Warning)
	// docs:end

	// Output:
	// warning set: true
	// near_limit: cr
}

func ExampleCounterflowEffectivenessPropagate() {
	// docs:start propagate
	values := []float64{2.0, 0.5}
	stdDevs := []float64{0.02, 0.01}
	corr := [][]float64{{1, 0.5}, {0.5, 1}} // correlation of ntu and cr
	result, err := hthx.CounterflowEffectivenessPropagate(values, stdDevs, corr)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("effectiveness %.6f +/- %.6f\n", result.Value, result.StdDev)
	fmt.Printf("gradient %.6f %.6f\n", result.Gradient[0], result.Gradient[1])
	// docs:end

	// Output:
	// effectiveness 0.774600 +/- 0.002479
	// gradient 0.138102 -0.203220
}

func ExampleSeriesCounterflowUnitEffectivenessU() {
	// docs:start unavailable
	eff := hthx.Measured[float64]{Value: 1.0, StdDev: 0.01}
	cr := hthx.Measured[float64]{Value: 0.5, StdDev: 0.01}
	_, err := hthx.SeriesCounterflowUnitEffectivenessU(eff, cr, 2)
	fmt.Printf("unavailable: %t\n", errors.Is(err, hthx.ErrUnavailable))
	// docs:end

	// Output:
	// unavailable: true
}
