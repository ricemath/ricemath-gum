package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 4)
	err := gum.OutputCorrelation([]float64{0.04, 0.02, 0.02, 0.09}, 2, out)
	fmt.Printf("%.6g %v\n", out, err)
}
