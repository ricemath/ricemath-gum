package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	values := []float64{1, 2, 2, 4, 3, 5}
	estimate := make([]float64, 2)
	covariance := make([]float64, 4)
	_ = gum.McMultivariateSummary(values, 2, estimate, covariance)
	work := make([]float64, 4+3)
	k, err := gum.McCoverageRegionFactor(values, 2, estimate, covariance, 0.5, work)
	fmt.Printf("%.6g %v\n", k, err)
}
