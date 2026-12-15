package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	t, err := gum.TypeAEvaluation([]float64{9, 10, 11})
	fmt.Printf("mean = %.6g, sd = %.6g, u = %.6g, nu = %.6g, err = %v\n", t.Mean, t.StandardDeviation, t.StandardUncertainty, t.DegreesOfFreedom, err)
}
