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
value, err := hthx.Effectiveness(hthx.Counterflow(), 2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example34() {
value, err := hthx.Rate(hthx.Counterflow(), 100.0, 20.0, 2.0, 3.0, 4.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f %.6f\n", value.Duty, value.THotOut, value.TColdOut)
}

func example35() {
value, err := hthx.Ntu(hthx.Counterflow(), 0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
}

func example36() {
value, err := hthx.SizeUa(hthx.Counterflow(), 100.0, 20.0, 2.0, 3.0, 60.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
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
}
