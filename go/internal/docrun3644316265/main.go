package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	values := []float64{9.8, 10.1, 10.0, 9.9, 10.2, 10.05, 9.95, 10.15, 9.85, 10.0, 9.9, 10.1, 10.05, 9.95, 10.2, 9.8, 10.0, 10.1, 9.9, 10.05}
	s, err := gum.NewMcSummary(values, 0.95)
	fmt.Printf("mean = %.6g, u = %.6g, low = %.6g, high = %.6g, err = %v\n", s.Mean, s.StandardUncertainty, s.SymmetricLow, s.SymmetricHigh, err)
}
