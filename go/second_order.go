package gum

// SecondOrderStandardUncertainty returns sqrt(sum_i c_i² u_i² +
// sum_ij (f_ij²/2 + c_i f_ijj) u_i² u_j²) for independent normal inputs.
// x and u share input units; the result has the model output unit. work holds
// one jet per input. InvalidInputError names x, u, or work in argument order.
// Nonfinite derivatives, negative variance, or a nonfinite result give NoValueError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/second_order/fn.second_order_standard_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/second_order.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func SecondOrderStandardUncertainty[T Float](model Model[Jet[T]], x, u []T, work []Jet[T]) (T, error) {
	if err := checkNotEmpty("x", x); err != nil {
		return 0, err
	}
	if err := checkAllFinite("x", x); err != nil {
		return 0, err
	}
	if err := checkLen("u", u, len(x)); err != nil {
		return 0, err
	}
	if err := checkAllNonNegative("u", u); err != nil {
		return 0, err
	}
	if err := checkLen("work", work, len(x)); err != nil {
		return 0, err
	}
	first, second := T(0), T(0)
	for i, ui := range u {
		ui2 := T(ui * ui)
		ci := T(0)
		for j, uj := range u {
			d, err := MixedDerivatives(model, x, i, j, work)
			if err != nil {
				return 0, err
			}
			if i == j {
				ci = d.DI
			}
			slope := d.DIj
			uj2 := T(uj * uj)
			second += T(T(T(T(T(slope*slope)/2)+T(d.DI*d.DIjj))*ui2) * uj2)
		}
		first += T(T(ci*ci) * ui2)
	}
	total := first + second
	if total < 0 {
		return 0, &NoValueError{Reason: "the second-order variance is negative"}
	}
	return value(sqrt(total))
}
