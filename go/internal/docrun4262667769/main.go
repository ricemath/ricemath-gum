package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBRectangular(0.3)
	fmt.Printf("%.6g %v\n", result, err)
}
