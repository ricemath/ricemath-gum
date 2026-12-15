package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageProbabilityTrapezoidal(2.0, 0.5)
	fmt.Printf("%.6g %v\n", result, err)
}
