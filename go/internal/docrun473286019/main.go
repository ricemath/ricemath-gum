package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	values := []float64{1, 2, 2, 4, 3, 5}
	estimate := make([]float64, 2)
	covariance := make([]float64, 4)
	err := gum.McMultivariateSummary(values, 2, estimate, covariance)
	fmt.Printf("mean = %.6g, cov = %.6g, err = %v\n", estimate, covariance, err)
}
