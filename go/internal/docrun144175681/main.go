package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.EffectiveDegreesOfFreedom([]float64{1, 1, 1}, []float64{0.5, 0.3, 0.2}, []float64{5, 10, 20})
	fmt.Printf("%.6g %v\n", result, err)
}
