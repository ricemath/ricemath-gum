package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 2)
	uc, err := gum.UncertaintyContributions([]float64{3, 2}, []float64{0.1, 0.2}, out)
	fmt.Printf("uc = %.6g, out = %.6g, err = %v\n", uc, out, err)
}
