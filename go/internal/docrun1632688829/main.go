package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageRegionProbability(2.0, 3)
	fmt.Printf("%.6g %v\n", result, err)
}
