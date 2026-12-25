package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.StudentTQuantile(0.975, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
