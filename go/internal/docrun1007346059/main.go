package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.StudentTCdf(2.0, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
