package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CombinedStandardUncertainty([]float64{3, 2}, []float64{0.1, 0.2})
	fmt.Printf("%.6g %v\n", result, err)
}
