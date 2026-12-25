package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.ExpandedUncertainty(0.5, 0.95, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
