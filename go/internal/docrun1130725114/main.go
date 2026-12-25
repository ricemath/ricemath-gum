package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	fmt.Printf("%.6g\n", gum.UniformOpen[float64](1<<63))
}
