package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageFactorTrapezoidal(0.95, 0.5)
	fmt.Printf("%.6g %v\n", result, err)
}
