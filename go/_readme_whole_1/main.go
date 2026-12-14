package main

import (
	"errors"
	"fmt"
	hthx "github.com/ricemath/ricemath-ht-hx-rust/go"
)

func main() {
	_, err := hthx.CounterflowEffectiveness(-1.0, 0.5)
	fmt.Println("invalid input:", errors.Is(err, hthx.ErrInvalidInput))
	var detail *hthx.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("input %s: %s\n", detail.Name, detail.Reason)
	}
}
