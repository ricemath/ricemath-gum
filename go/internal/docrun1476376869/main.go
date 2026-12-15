package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

type fixedWord struct{ word uint64 }

func (f *fixedWord) NextU64() uint64 { return f.word }

func main() {
	rng := &fixedWord{word: 1 << 63}
	d := gum.NewRectangular(1.0, 3.0)
	x, err := gum.Sample(d, rng)
	fmt.Printf("%.6g %v\n", x, err)
}
