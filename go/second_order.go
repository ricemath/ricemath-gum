package gum

// SecondOrderStandardUncertainty returns sqrt(sum_i c_i² u_i² +
// sum_ij (f_ij²/2 + c_i f_ijj) u_i² u_j²) for independent normal inputs.
// x and u share input units; the result has the model output unit. work holds
// one jet per input. InvalidInputError names x, u, or work in argument order.
// Nonfinite derivatives, negative variance, or a nonfinite result give NoValueError.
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
			second = T(T(T(T(T(slope*slope)/2)+T(d.DI*d.DIjj))*ui2)*uj2) + second
		}
		first = T(T(ci*ci)*ui2) + first
	}
	total := first + second
	if total < 0 {
		return 0, &NoValueError{Reason: "the second-order variance is negative"}
	}
	return value(sqrt(total))
}
