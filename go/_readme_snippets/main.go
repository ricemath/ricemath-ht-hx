package main

import (
	"errors"
	"fmt"

	hthx "ricemath.com/ht-hx"
)

var _ = errors.Is

func example0() {
value, err := hthx.CounterflowEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example1() {
value, err := hthx.ParallelFlowEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example2() {
value, err := hthx.PhaseChangeEffectiveness(2.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example3() {
value, err := hthx.ShellTubeEffectiveness(2.0, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example4() {
value, err := hthx.CrossflowUnmixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example5() {
value, err := hthx.CrossflowUnmixedEffectivenessApprox(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example6() {
value, err := hthx.CrossflowCmaxMixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example7() {
value, err := hthx.CrossflowCminMixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example8() {
value, err := hthx.CrossflowBothMixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example9() {
value, err := hthx.CounterflowNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example10() {
value, err := hthx.ParallelFlowNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example11() {
value, err := hthx.PhaseChangeNtu(0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example12() {
value, err := hthx.ShellTubeNtu(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example13() {
value, err := hthx.CrossflowUnmixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example14() {
value, err := hthx.CrossflowCmaxMixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example15() {
value, err := hthx.CrossflowCminMixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example16() {
value, err := hthx.CrossflowBothMixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example17() {
value, err := hthx.CrossflowBothMixedPeak(0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
}

func example18() {
value, err := hthx.SeriesCounterflowEffectiveness(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example19() {
value, err := hthx.SeriesCounterflowUnitEffectiveness(0.6, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example20() {
value, err := hthx.SeriesParallelEffectiveness(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example21() {
value, err := hthx.SeriesParallelUnitEffectiveness(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example22() {
value, err := hthx.CounterflowTemperaturesAt(100.0, 20.0, 2.0, 3.0, 4.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
}

func example23() {
value, err := hthx.ParallelFlowTemperaturesAt(100.0, 20.0, 2.0, 3.0, 4.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
}

func example24() {
value, err := hthx.LogMeanTemperatureDifference(30.0, 10.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example25() {
value, err := hthx.CounterflowLmtd(100.0, 60.0, 20.0, 40.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example26() {
value, err := hthx.ParallelFlowLmtd(100.0, 60.0, 20.0, 40.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example27() {
value, err := hthx.PAndR(20.0, 40.0, 100.0, 60.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
}

func example28() {
value, err := hthx.MeanTemperatureDifference(hthx.Counterflow(), 100.0, 60.0, 20.0, 40.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example29() {
value, err := hthx.UaFromTemperatures(hthx.Counterflow(), 100.0, 60.0, 20.0, 40.0, 80.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example30() {
value, err := hthx.ShellTubeCorrectionFactor(0.4, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example31() {
value, err := hthx.ShellTubeMaxP(0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example32() {
value, err := hthx.CorrectionFactor(hthx.ShellTube(2), 0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example33() {
value, err := hthx.CrossflowBothMixedCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example34() {
value, err := hthx.Effectiveness(hthx.Counterflow(), 2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example35() {
value, err := hthx.Rate(hthx.Counterflow(), 100.0, 20.0, 2.0, 3.0, 4.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f %.6f\n", value.Duty, value.THotOut, value.TColdOut)
}

func example36() {
value, err := hthx.Ntu(hthx.Counterflow(), 0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example37() {
value, err := hthx.SizeUa(hthx.Counterflow(), 100.0, 20.0, 2.0, 3.0, 60.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example38() {
value, err := hthx.ShellFP(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example39() {
value, err := hthx.ShellFNtu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example40() {
value, err := hthx.ShellFCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example41() {
value, err := hthx.ShellJP(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example42() {
value, err := hthx.ShellJNtu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example43() {
value, err := hthx.ShellJCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example44() {
value, err := hthx.ShellJ2P(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example45() {
value, err := hthx.ShellJ2Ntu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example46() {
value, err := hthx.ShellJ2CorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example47() {
value, err := hthx.ShellXP(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example48() {
value, err := hthx.ShellXNtu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example49() {
value, err := hthx.ShellXCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example50() {
r, err := hthx.PAndRU(hthx.Measured[float64]{Value: 20, StdDev: 0.5}, hthx.Measured[float64]{Value: 50, StdDev: 0.5}, hthx.Measured[float64]{Value: 100, StdDev: 0.5}, hthx.Measured[float64]{Value: 60, StdDev: 0.5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r[0].StdDev)
}

func example51() {
r, err := hthx.PAndRPropagate([]float64{20, 50, 100, 60}, []float64{0.5, 0.5, 0.5, 0.5}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r[1].Gradient[0])
}

func example52() {
r, err := hthx.MeanTemperatureDifferenceU(hthx.Counterflow(), hthx.Measured[float64]{Value: 100, StdDev: 0.5}, hthx.Measured[float64]{Value: 60, StdDev: 0.5}, hthx.Measured[float64]{Value: 20, StdDev: 0.5}, hthx.Measured[float64]{Value: 50, StdDev: 0.5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.StdDev)
}

func example53() {
r, err := hthx.MeanTemperatureDifferencePropagate(hthx.Counterflow(), []float64{100, 60, 20, 50}, []float64{0.5, 0.5, 0.5, 0.5}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.Gradient[0])
}

func example54() {
r, err := hthx.PhaseChangeNtuU(hthx.Measured[float64]{Value: 0.5, StdDev: 0.01})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.StdDev)
}

func example55() {
r, err := hthx.PhaseChangeNtuPropagate([]float64{0.5}, []float64{0.01}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.Gradient[0])
}

func example56() {
r, err := hthx.UaFromTemperaturesU(hthx.Counterflow(), hthx.Measured[float64]{Value: 100, StdDev: 0.5}, hthx.Measured[float64]{Value: 60, StdDev: 0.5}, hthx.Measured[float64]{Value: 20, StdDev: 0.5}, hthx.Measured[float64]{Value: 50, StdDev: 0.5}, hthx.Measured[float64]{Value: 1000, StdDev: 10})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.StdDev)
}

func example57() {
r, err := hthx.UaFromTemperaturesPropagate(hthx.Counterflow(), []float64{100, 60, 20, 50, 1000}, []float64{0.5, 0.5, 0.5, 0.5, 10}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.Gradient[4])
}

func main() {
	fmt.Println("=== 0")
	example0()
	fmt.Println("=== 1")
	example1()
	fmt.Println("=== 2")
	example2()
	fmt.Println("=== 3")
	example3()
	fmt.Println("=== 4")
	example4()
	fmt.Println("=== 5")
	example5()
	fmt.Println("=== 6")
	example6()
	fmt.Println("=== 7")
	example7()
	fmt.Println("=== 8")
	example8()
	fmt.Println("=== 9")
	example9()
	fmt.Println("=== 10")
	example10()
	fmt.Println("=== 11")
	example11()
	fmt.Println("=== 12")
	example12()
	fmt.Println("=== 13")
	example13()
	fmt.Println("=== 14")
	example14()
	fmt.Println("=== 15")
	example15()
	fmt.Println("=== 16")
	example16()
	fmt.Println("=== 17")
	example17()
	fmt.Println("=== 18")
	example18()
	fmt.Println("=== 19")
	example19()
	fmt.Println("=== 20")
	example20()
	fmt.Println("=== 21")
	example21()
	fmt.Println("=== 22")
	example22()
	fmt.Println("=== 23")
	example23()
	fmt.Println("=== 24")
	example24()
	fmt.Println("=== 25")
	example25()
	fmt.Println("=== 26")
	example26()
	fmt.Println("=== 27")
	example27()
	fmt.Println("=== 28")
	example28()
	fmt.Println("=== 29")
	example29()
	fmt.Println("=== 30")
	example30()
	fmt.Println("=== 31")
	example31()
	fmt.Println("=== 32")
	example32()
	fmt.Println("=== 33")
	example33()
	fmt.Println("=== 34")
	example34()
	fmt.Println("=== 35")
	example35()
	fmt.Println("=== 36")
	example36()
	fmt.Println("=== 37")
	example37()
	fmt.Println("=== 38")
	example38()
	fmt.Println("=== 39")
	example39()
	fmt.Println("=== 40")
	example40()
	fmt.Println("=== 41")
	example41()
	fmt.Println("=== 42")
	example42()
	fmt.Println("=== 43")
	example43()
	fmt.Println("=== 44")
	example44()
	fmt.Println("=== 45")
	example45()
	fmt.Println("=== 46")
	example46()
	fmt.Println("=== 47")
	example47()
	fmt.Println("=== 48")
	example48()
	fmt.Println("=== 49")
	example49()
	fmt.Println("=== 50")
	example50()
	fmt.Println("=== 51")
	example51()
	fmt.Println("=== 52")
	example52()
	fmt.Println("=== 53")
	example53()
	fmt.Println("=== 54")
	example54()
	fmt.Println("=== 55")
	example55()
	fmt.Println("=== 56")
	example56()
	fmt.Println("=== 57")
	example57()
}
