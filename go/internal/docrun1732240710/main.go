package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Jet[float64]](func(x []gum.Jet[float64]) gum.Jet[float64] { return x[0].Mul(x[1]) })
	work := make([]gum.Jet[float64], 2)
	d, err := gum.MixedDerivatives(model, []float64{2, 3}, 0, 1, work)
	fmt.Printf("value = %.6g, d_i = %.6g, d_j = %.6g, d_ij = %.6g, err = %v\n", d.Value, d.DI, d.DJ, d.DIj, err)
}
