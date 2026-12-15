package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageFactor(0.95, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
