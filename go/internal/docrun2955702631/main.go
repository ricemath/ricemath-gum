package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Dual[float64]](func(x []gum.Dual[float64]) gum.Dual[float64] { return x[0].Mul(x[1]) })
	x := []float64{2, 3}
	work := make([]gum.Dual[float64], len(x))
	c := make([]float64, len(x))
	y, err := gum.SensitivityCoefficients(model, x, work, c)
	fmt.Printf("y = %.6g, c = %.6g, err = %v\n", y, c, err)
}
