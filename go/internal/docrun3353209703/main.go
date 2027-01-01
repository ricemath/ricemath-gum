package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Jet[float64]](func(x []gum.Jet[float64]) gum.Jet[float64] { return x[0].Mul(x[1]) })
	work := make([]gum.Jet[float64], 2)
	u, err := gum.SecondOrderStandardUncertainty(model, []float64{2, 3}, []float64{0.1, 0.2}, work)
	fmt.Printf("%.6g %v\n", u, err)
}
