package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.NormalCdf(1.96)
	fmt.Printf("%.6g %v\n", result, err)
}
