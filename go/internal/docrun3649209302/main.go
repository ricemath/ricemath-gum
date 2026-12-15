package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageProbability(2.0, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
