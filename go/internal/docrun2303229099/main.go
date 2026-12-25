package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	c := []float64{-0.002173083131720221}
	u := []float64{0.008765454478991595}
	uc, err := gum.CombinedStandardUncertainty(c, u)
	fmt.Printf("uc = %.10g, err = %v\n", uc, err)
}
