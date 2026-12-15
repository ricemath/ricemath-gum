package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CombinedStandardUncertaintyCovariance([]float64{1, 1}, []float64{0.01, 0.005, 0.005, 0.01})
	fmt.Printf("%.6g %v\n", result, err)
}
