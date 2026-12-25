package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.NormalQuantile(0.975)
	fmt.Printf("%.6g %v\n", result, err)
}
