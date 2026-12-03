package gum

import "math"

// Budget holds y=f(x), uc, nu_eff, k and U=k uc. Y, uc and U have output units;
// nu_eff and k are dimensionless. UncertaintyBudget reports calculation errors.
type Budget[T Float] struct {
	Y, CombinedStandardUncertainty, EffectiveDegreesOfFreedom, CoverageFactor, ExpandedUncertainty T
}

// UncertaintyBudget evaluates y=f(x), uc, Welch nu_eff, k and U=k uc, writing dy/dx to c.
// Y, uc and U have output units; r and nu are dimensionless. Nil r selects independence.
// InvalidInputError names x, work, c, u, nu, p, then r; finite nu with r is invalid.
// NoValueError reports nonfinite model/results or zero uc with finite nu; NoConvergenceError reports quantile failure.
func UncertaintyBudget[T Float](model Model[Dual[T]], x, u, nu, r []T, p T, work []Dual[T], c []T) (Budget[T], error) {
	var b Budget[T]
	y, err := SensitivityCoefficients(model, x, work, c)
	if err != nil {
		return b, err
	}
	if err = checkLen("u", u, len(x)); err != nil {
		return b, err
	}
	if err = checkAllNonNegative("u", u); err != nil {
		return b, err
	}
	if err = checkNu(nu, len(x)); err != nil {
		return b, err
	}
	if !isFinite(p) || p <= 0 || p >= 1 {
		return b, invalid("p", "must be finite and strictly between 0 and 1")
	}
	allInfinite := true
	for _, v := range nu {
		allInfinite = allInfinite && !isFinite(v)
	}
	if r != nil && !allInfinite {
		return b, invalid("nu", "correlated inputs require infinite degrees of freedom")
	}
	var uc T
	if r != nil {
		uc, err = CombinedStandardUncertaintyCorrelated(c, u, r)
	} else {
		uc, err = CombinedStandardUncertainty(c, u)
	}
	if err != nil {
		return b, err
	}
	ne := T(math.Inf(1))
	if !allInfinite {
		ne, err = EffectiveDegreesOfFreedom(c, u, nu)
		if err != nil {
			return b, err
		}
	}
	k, err := CoverageFactor(p, ne)
	if err != nil {
		return b, err
	}
	expanded, err := value(T(k * uc))
	if err != nil {
		return b, err
	}
	return Budget[T]{Y: y, CombinedStandardUncertainty: uc, EffectiveDegreesOfFreedom: ne, CoverageFactor: k, ExpandedUncertainty: expanded}, nil
}

// UncertaintyContributions writes |c[i]| u[i] and returns uc=sqrt(sum (c u)^2), in output units.
// InvalidInputError names c, u, then out; NoValueError reports nonfinite contributions/results.
func UncertaintyContributions[T Float](c, u, out []T) (T, error) {
	if err := checkContributions(c, u, out); err != nil {
		return 0, err
	}
	uc, err := CombinedStandardUncertainty(c, u)
	if err != nil {
		return 0, err
	}
	for i, ci := range c {
		out[i] = abs(ci) * u[i]
	}
	return uc, nil
}

// ContributionShares writes (|c[i]|u[i]/m)^2 / sum (|c|u/m)^2, dimensionless, and returns uc in output units.
// InvalidInputError names c, u, then out; NoValueError reports zero uc or nonfinite contributions/results.
func ContributionShares[T Float](c, u, out []T) (T, error) {
	if err := checkContributions(c, u, out); err != nil {
		return 0, err
	}
	uc, err := CombinedStandardUncertainty(c, u)
	if err != nil {
		return 0, err
	}
	if uc <= 0 {
		return 0, &NoValueError{Reason: "zero uncertainty has no variance shares"}
	}
	var m, sum T
	for i, ci := range c {
		m = fmax(m, T(abs(ci)*u[i]))
	}
	for i, ci := range c {
		v := T(abs(ci)*u[i]) / m
		out[i] = v * v
		sum += out[i]
	}
	for i := range out {
		out[i] /= sum
	}
	return uc, nil
}

func checkContributions[T Float](c, u, out []T) error {
	if err := checkCU(c, u); err != nil {
		return err
	}
	return checkLen("out", out, len(c))
}

// RelativeUncertaintyPowerModel returns sqrt(sum (p[i] u[i]/x[i])^2), dimensionless.
// For Y=constant product X^p, x and u share input units. InvalidInputError names p, x, then u;
// x must be nonzero. NoValueError reports nonfinite terms/results.
func RelativeUncertaintyPowerModel[T Float](p, x, u []T) (T, error) {
	if err := checkNotEmpty("p", p); err != nil {
		return 0, err
	}
	if err := checkAllFinite("p", p); err != nil {
		return 0, err
	}
	if err := checkLen("x", x, len(p)); err != nil {
		return 0, err
	}
	if err := checkAllFinite("x", x); err != nil {
		return 0, err
	}
	for _, xi := range x {
		if abs(xi) <= 0 {
			return 0, invalid("x", "each value must be nonzero")
		}
	}
	if err := checkLen("u", u, len(p)); err != nil {
		return 0, err
	}
	if err := checkAllNonNegative("u", u); err != nil {
		return 0, err
	}
	var m, sum T
	for i, pi := range p {
		v, err := value(abs(T(pi*u[i]) / x[i]))
		if err != nil {
			return 0, err
		}
		m = fmax(m, v)
	}
	if m <= 0 {
		return 0, nil
	}
	for i, pi := range p {
		v := abs(T(pi*u[i])/x[i]) / m
		sum += T(v * v)
	}
	return value(T(m * sqrt(sum)))
}
