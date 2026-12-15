package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CombinedStandardUncertaintyCorrelated([]float64{1, 1}, []float64{0.1, 0.1}, []float64{1, 0.5, 0.5, 1})
	fmt.Printf("%.6g %v\n", result, err)
}
