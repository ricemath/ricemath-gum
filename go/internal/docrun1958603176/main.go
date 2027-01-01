package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBCurvilinearTrapezoidal(0.3, 0.1)
	fmt.Printf("%.6g %v\n", result, err)
}
