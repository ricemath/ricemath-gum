package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.RelativeUncertaintyPowerModel([]float64{1, 1}, []float64{2, 3}, []float64{0.1, 0.2})
	fmt.Printf("%.6g %v\n", result, err)
}
