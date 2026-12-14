package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 4)
	err := gum.OutputCovariance([]float64{1, 2, 3, 4}, 2, []float64{0.01, 0, 0, 0.04}, out)
	fmt.Printf("%.6g %v\n", out, err)
}
