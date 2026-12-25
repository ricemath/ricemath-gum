package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageFactorArcsine(0.95)
	fmt.Printf("%.6g %v\n", result, err)
}
