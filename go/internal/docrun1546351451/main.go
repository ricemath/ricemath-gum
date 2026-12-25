package main

import (
	"errors"
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	_, err := gum.CombinedStandardUncertainty([]float64{}, []float64{})
	var bad *gum.InvalidInputError
	fmt.Println(errors.Is(err, gum.ErrInvalidInput), errors.Is(err, gum.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name = %s, text = %v\n", bad.Name, err)
	}
}
