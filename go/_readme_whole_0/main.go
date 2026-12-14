package main

import (
	"fmt"
	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
)

func main() {
	hot, cold := 100.0, 20.0 // inlet temperatures, degrees C
	result, err := hthx.Rate(hthx.Counterflow(), hot, cold, 2.0, 3.0, 4.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("duty %.6f W, hot outlet %.6f C, cold outlet %.6f C\n", result.Duty, result.THotOut, result.TColdOut)
}
