package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeACovarianceOfMeans([]float64{1, 2, 3, 4}, []float64{2, 4, 5, 9})
	fmt.Printf("%.6g %v\n", result, err)
}
