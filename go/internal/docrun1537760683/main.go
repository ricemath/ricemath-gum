package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	v, err := gum.NewGumValidation(10.0, 0.5, 9.5, 10.5, 0.25, 2)
	fmt.Printf("d_low = %.6g, d_high = %.6g, delta = %.6g, passed = %v, err = %v\n", v.DLow, v.DHigh, v.Delta, v.Passed, err)
}
