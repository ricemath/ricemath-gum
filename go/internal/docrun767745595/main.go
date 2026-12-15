package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

type splitMix struct{ state uint64 }

func (s *splitMix) NextU64() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func main() {
	model := gum.ModelFunc[gum.Plain[float64]](func(x []gum.Plain[float64]) gum.Plain[float64] { return x[0].Mul(x[1]) })
	inputs := []gum.Distribution[float64]{gum.NewNormal(2.0, 0.1), gum.NewNormal(3.0, 0.2)}
	x := make([]float64, 2)
	values := make([]float64, 100000)
	r, err := gum.MonteCarloAdaptive(model, inputs, &splitMix{state: 1}, 0.95, 1, x, values)
	fmt.Printf("mean = %.3g, u = %.3g, trials = %d, err = %v\n", r.Summary.Mean, r.Summary.StandardUncertainty, r.Trials, err)
}
