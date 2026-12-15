package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Dual[float64]](func(x []gum.Dual[float64]) gum.Dual[float64] { return x[0].Mul(x[1]) })
	work := make([]gum.Dual[float64], 2)
	c := make([]float64, 2)
	b, err := gum.UncertaintyBudget(model, []float64{2, 3}, []float64{0.1, 0.2}, []float64{10, 10}, nil, 0.95, work, c)
	fmt.Printf("y = %.6g, uc = %.6g, nu_eff = %.6g, k = %.6g, U = %.6g, err = %v\n", b.Y, b.CombinedStandardUncertainty, b.EffectiveDegreesOfFreedom, b.CoverageFactor, b.ExpandedUncertainty, err)
}
