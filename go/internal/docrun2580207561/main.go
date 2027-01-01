package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBTrapezoidal(0.3, 0.5)
	fmt.Printf("%.6g %v\n", result, err)
}
