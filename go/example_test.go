package gum_test

import (
	"errors"
	"fmt"

	gum "github.com/ricemath/ricemath-gum-rust/go"
)

func ExampleCombinedStandardUncertainty() {
	// docs:start
	c := []float64{-0.002173083131720221}
	u := []float64{0.008765454478991595}
	uc, err := gum.CombinedStandardUncertainty(c, u)
	fmt.Printf("uc = %.10g, err = %v\n", uc, err)
	// docs:end
	// Output:
	// uc = 1.904806127e-05, err = <nil>
}

func ExampleSensitivityCoefficients() {
	// y = x0 + 2*x1 - 3*x2 at x = (1, 2, 3).
	model := gum.ModelFunc[gum.Dual[float64]](func(x []gum.Dual[float64]) gum.Dual[float64] {
		two, three := x[0].From(2), x[0].From(3)
		return x[0].Add(two.Mul(x[1])).Sub(three.Mul(x[2]))
	})
	x := []float64{1, 2, 3}
	work := make([]gum.Dual[float64], len(x))
	c := make([]float64, len(x))
	y, err := gum.SensitivityCoefficients(model, x, work, c)
	fmt.Printf("y = %.10g, c = %.10g, err = %v\n", y, c, err)
	// Output:
	// y = -4, c = [1 2 -3], err = <nil>
}

func ExampleNormalCdf() {
	p, err := gum.NormalCdf(-37.5)
	fmt.Printf("p = %.10g, err = %v\n", p, err)
	// Output:
	// p = 4.60535301e-308, err = <nil>
}

func ExampleStudentTCdf() {
	p, err := gum.StudentTCdf(-100000000.0, 0.5)
	fmt.Printf("p = %.10g, err = %v\n", p, err)
	// Output:
	// p = 3.207009754e-05, err = <nil>
}

func Example_errors() {
	// docs:start
	_, err := gum.CombinedStandardUncertainty([]float64{}, []float64{})
	var bad *gum.InvalidInputError
	fmt.Println(errors.Is(err, gum.ErrInvalidInput), errors.Is(err, gum.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name = %s, text = %v\n", bad.Name, err)
	}
	// docs:end
	// Output:
	// true false
	// name = c, text = invalid input c: must hold at least one value
}
