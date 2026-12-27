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
... (+174 lines) [see remaining: rtk proxy git show be6e42d396123821543f8f5145ea7c5e92438af9:go/_readme_snippets/main.go | tail -n +463]
