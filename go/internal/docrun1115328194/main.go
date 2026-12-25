package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageRegionFactor(0.95, 3)
	fmt.Printf("%.6g %v\n", result, err)
}
