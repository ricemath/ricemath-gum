package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBDegreesOfFreedom(0.25)
	fmt.Printf("%.6g %v\n", result, err)
}
