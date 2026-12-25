package gum

import "math"

// Limits of the score classes: En 1; z, zeta and z' 2 (warning) and 3 (action).
const (
	EnLimit           = 1.0
	ScoreWarningLimit = 2.0
	ScoreActionLimit  = 3.0
)

const (
	cmpExpandedK      = 2.0
	cmpBracketSteps   = 2000
	cmpBisectionSteps = 4000
)

// ScoreKind selects the score whose limits classify a value.
type ScoreKind int

const (
	// ScoreEn is the En number.
	ScoreEn ScoreKind = iota
	// ScoreZeta is the zeta score.
	ScoreZeta
	// ScoreZ is the z score.
	ScoreZ
	// ScoreZPrime is the z' score.
	ScoreZPrime
)

// ScoreClass is the class of a score.
type ScoreClass int

const (
	// Satisfactory means the score is within the first limit.
	Satisfactory ScoreClass = iota
	// Questionable means the score is above the first and within the second limit.
	Questionable
	// Unsatisfactory means the score is above the second limit.
	Unsatisfactory
)

// Equivalence is a degree of equivalence: d, its standard uncertainty and 2 u(d).
type Equivalence[T Float] struct{ D, U, Expanded T }

// Consensus is a consensus value: mean, its standard uncertainty and tau squared.
type Consensus[T Float] struct{ Mean, U, Tau2 T }

func cmpFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return invalid(name, "must be finite")
}

func cmpNonNegative[T Float](name string, v T) error {
	if isFinite(v) && v >= 0 {
		return nil
	}
	return invalid(name, "must be finite and at least 0")
}

func cmpRSS[T Float](a, b T) T {
	a, b = abs(a), abs(b)
	m := fmax(a, b)
	if m == 0 {
		return 0
	}
	p, q := a/m, b/m
	return m * sqrt(p*p+q*q)
}

func cmpRatio[T Float](num, den T) (T, error) {
	if den == 0 {
		return 0, &NoValueError{Reason: "the denominator of the score is 0"}
	}
	return value(num / den)
}

func cmpLists[T Float](values, uncertainties []T) error {
	if len(values) < 2 {
		return invalid("values", "must hold at least two values")
	}
	if err := checkAllFinite("values", values); err != nil {
		return err
	}
	if len(uncertainties) != len(values) {
		return invalid("uncertainties", "has the wrong length")
	}
	for _, u := range uncertainties {
		if !isFinite(u) || u <= 0 {
			return invalid("uncertainties", "each value must be finite and greater than 0")
		}
	}
	return nil
}

func cmpWeighted[T Float](values, uncertainties []T, tau2 T) (mean, sw T) {
	var swx T
	for i, x := range values {
		w := 1 / (uncertainties[i]*uncertainties[i] + tau2)
		sw += w
		swx += w * x
	}
	return swx / sw, sw
}

func cmpChiSum[T Float](values, uncertainties []T, tau2, m T) T {
	var s T
	for i, x := range values {
		d := x - m
		s += d * d / (uncertainties[i]*uncertainties[i] + tau2)
	}
	return s
}

// EnNumber returns (x - xRef)/sqrt(U_x² + U_ref²) from expanded uncertainties. Errors:
// InvalidInputError named x, expanded_u_x, x_ref or expanded_u_ref; NoValueError when both uncertainties are 0.
func EnNumber[T Float](x, expandedUX, xRef, expandedURef T) (T, error) {
	if err := cmpFinite("x", x); err != nil {
		return 0, err
	}
	if err := cmpNonNegative("expanded_u_x", expandedUX); err != nil {
		return 0, err
	}
	if err := cmpFinite("x_ref", xRef); err != nil {
		return 0, err
	}
	if err := cmpNonNegative("expanded_u_ref", expandedURef); err != nil {
		return 0, err
	}
	return cmpRatio(x-xRef, cmpRSS(expandedUX, expandedURef))
}

// ZetaScore returns (x - xRef)/sqrt(u_x² + u_ref²) from standard uncertainties. Errors as EnNumber with names u_x and u_ref.
func ZetaScore[T Float](x, uX, xRef, uRef T) (T, error) {
	if err := cmpFinite("x", x); err != nil {
		return 0, err
	}
	if err := cmpNonNegative("u_x", uX); err != nil {
		return 0, err
	}
	if err := cmpFinite("x_ref", xRef); err != nil {
		return 0, err
	}
	if err := cmpNonNegative("u_ref", uRef); err != nil {
		return 0, err
	}
	return cmpRatio(x-xRef, cmpRSS(uX, uRef))
}

// ZScore returns (x - assigned)/sigmaPt. Errors: InvalidInputError named x, assigned or sigma_pt.
func ZScore[T Float](x, assigned, sigmaPt T) (T, error) {
	if err := cmpFinite("x", x); err != nil {
		return 0, err
	}
	if err := cmpFinite("assigned", assigned); err != nil {
		return 0, err
	}
	if !isFinite(sigmaPt) || sigmaPt <= 0 {
		return 0, invalid("sigma_pt", "must be finite and greater than 0")
	}
	return cmpRatio(x-assigned, sigmaPt)
}

// ZPrimeScore returns (x - assigned)/sqrt(sigmaPt² + uAssigned²). Errors as ZScore, and u_assigned.
func ZPrimeScore[T Float](x, assigned, sigmaPt, uAssigned T) (T, error) {
	if err := cmpFinite("x", x); err != nil {
		return 0, err
	}
	if err := cmpFinite("assigned", assigned); err != nil {
		return 0, err
	}
	if !isFinite(sigmaPt) || sigmaPt <= 0 {
		return 0, invalid("sigma_pt", "must be finite and greater than 0")
	}
	if err := cmpNonNegative("u_assigned", uAssigned); err != nil {
		return 0, err
	}
	return cmpRatio(x-assigned, cmpRSS(sigmaPt, uAssigned))
}

// ClassifyScore classifies a score by the limits of its kind. Error: InvalidInputError named score.
func ClassifyScore[T Float](score T, kind ScoreKind) (ScoreClass, error) {
	if err := cmpFinite("score", score); err != nil {
		return 0, err
	}
	a := abs(score)
	first, second := T(ScoreWarningLimit), T(ScoreActionLimit)
	if kind == ScoreEn {
		first, second = T(EnLimit), T(EnLimit)
	}
	switch {
	case a <= first:
		return Satisfactory, nil
	case a <= second:
		return Questionable, nil
	}
	return Unsatisfactory, nil
}

// DegreeOfEquivalence returns d = x - xRef, u(d) and 2 u(d), with the covariance of x and xRef.
// Errors: InvalidInputError named x, u_x, x_ref, u_ref or covariance; NoValueError when the variance is negative.
func DegreeOfEquivalence[T Float](x, uX, xRef, uRef, covariance T) (Equivalence[T], error) {
	if err := cmpFinite("x", x); err != nil {
		return Equivalence[T]{}, err
	}
	if err := cmpNonNegative("u_x", uX); err != nil {
		return Equivalence[T]{}, err
	}
	if err := cmpFinite("x_ref", xRef); err != nil {
		return Equivalence[T]{}, err
	}
	if err := cmpNonNegative("u_ref", uRef); err != nil {
		return Equivalence[T]{}, err
	}
	if err := cmpFinite("covariance", covariance); err != nil {
		return Equivalence[T]{}, err
	}
	v := uX*uX + uRef*uRef - 2*covariance
	if v < 0 {
		return Equivalence[T]{}, &NoValueError{Reason: "the variance of the difference is negative"}
	}
	return cmpEquivalence(x-xRef, sqrt(v))
}

func cmpEquivalence[T Float](d, u T) (Equivalence[T], error) {
	u, err := value(u)
	if err != nil {
		return Equivalence[T]{}, err
	}
	d, err = value(d)
	if err != nil {
		return Equivalence[T]{}, err
	}
	e, err := value(T(cmpExpandedK) * u)
	if err != nil {
		return Equivalence[T]{}, err
	}
	return Equivalence[T]{D: d, U: u, Expanded: e}, nil
}

// PairwiseDegreeOfEquivalence is DegreeOfEquivalence with covariance 0.
func PairwiseDegreeOfEquivalence[T Float](xI, uI, xJ, uJ T) (Equivalence[T], error) {
	return DegreeOfEquivalence(xI, uI, xJ, uJ, 0)
}

// DegreeOfEquivalenceToWeightedMean returns the degree of equivalence of value i to the
// weighted mean of all values, with u² = u_i² - 1/sum(w). Errors: InvalidInputError named
// values, uncertainties or i; NoValueError when the variance is not positive.
func DegreeOfEquivalenceToWeightedMean[T Float](values, uncertainties []T, i int) (Equivalence[T], error) {
	if err := cmpLists(values, uncertainties); err != nil {
		return Equivalence[T]{}, err
	}
	if i < 0 || i >= len(values) {
		return Equivalence[T]{}, invalid("i", "must be less than the number of values")
	}
	xRef, sw := cmpWeighted(values, uncertainties, 0)
	v := uncertainties[i]*uncertainties[i] - 1/sw
	if isNaN(v) || v < 0 {
		return Equivalence[T]{}, &NoValueError{Reason: "the variance of the difference is not positive"}
	}
	return cmpEquivalence(values[i]-xRef, sqrt(v))
}

func cmpChiSquareUpper[T Float](chi2 T, dof uint32) T {
	if chi2 <= 0 {
		return 1
	}
	h := chi2 * 0.5
	lnH := ln(h)
	var sum T
	if dof%2 == 0 {
		for j := uint32(0); j < dof/2; j++ {
			jf := T(j)
			sum += exp(-h + jf*lnH - lnGamma(jf+1))
		}
	} else {
		for j := uint32(1); j <= (dof-1)/2; j++ {
			jf := T(j) - 0.5
			sum += exp(-h + jf*lnH - lnGamma(jf+1))
		}
		sum += erfc(sqrt(h))
	}
	return fmin(sum, 1)
}

// ConsistencyChiSquare returns chi², the degrees of freedom n-1 and the upper-tail probability
// for values with standard uncertainties. Errors: InvalidInputError named values or uncertainties.
func ConsistencyChiSquare[T Float](values, uncertainties []T) (chi2 T, dof int, p T, err error) {
	if err = cmpLists(values, uncertainties); err != nil {
		return
	}
	m, _ := cmpWeighted(values, uncertainties, 0)
	chi2, err = value(cmpChiSum(values, uncertainties, 0, m))
	if err != nil {
		return 0, 0, 0, err
	}
	dof = len(values) - 1
	return chi2, dof, cmpChiSquareUpper(chi2, uint32(dof)), nil
}

func cmpConsensusFrom[T Float](values, uncertainties []T, tau2 T) (Consensus[T], error) {
	m, sw := cmpWeighted(values, uncertainties, tau2)
	m, err := value(m)
	if err != nil {
		return Consensus[T]{}, err
	}
	u, err := value(sqrt(1 / sw))
	if err != nil {
		return Consensus[T]{}, err
	}
	return Consensus[T]{Mean: m, U: u, Tau2: tau2}, nil
}

// ConsensusDerSimonianLaird returns the random-effects mean, its standard uncertainty and tau².
// Errors: InvalidInputError named values or uncertainties.
func ConsensusDerSimonianLaird[T Float](values, uncertainties []T) (Consensus[T], error) {
	if err := cmpLists(values, uncertainties); err != nil {
		return Consensus[T]{}, err
	}
	m, s1 := cmpWeighted(values, uncertainties, 0)
	q := cmpChiSum(values, uncertainties, 0, m)
	var s2 T
	for _, u := range uncertainties {
		w := 1 / (u * u)
		s2 += w * w
	}
	dof := T(len(values) - 1)
	tau2, err := value((q - dof) / (s1 - s2/s1))
	if err != nil {
		return Consensus[T]{}, err
	}
	return cmpConsensusFrom(values, uncertainties, fmax(tau2, 0))
}

func cmpMandelPauleF[T Float](values, uncertainties []T, tau2, dof T) T {
	m, _ := cmpWeighted(values, uncertainties, tau2)
	return cmpChiSum(values, uncertainties, tau2, m) - dof
}

// ConsensusMandelPaule returns the Mandel-Paule mean, its standard uncertainty and tau².
// Errors: InvalidInputError named values or uncertainties; NoConvergenceError when no root is bracketed.
func ConsensusMandelPaule[T Float](values, uncertainties []T) (Consensus[T], error) {
	if err := cmpLists(values, uncertainties); err != nil {
		return Consensus[T]{}, err
	}
	dof := T(len(values) - 1)
	if cmpMandelPauleF(values, uncertainties, 0, dof) <= 0 {
		return cmpConsensusFrom(values, uncertainties, 0)
	}
	lo, hi := T(0), T(1)
	mn, mx := T(math.Inf(1)), T(math.Inf(-1))
	for _, v := range values {
		mn, mx = fmin(mn, v), fmax(mx, v)
	}
	if spread := mx - mn; spread > 0 {
		hi = spread * spread
	}
	bracketed := false
	for range cmpBracketSteps {
		if cmpMandelPauleF(values, uncertainties, hi, dof) <= 0 {
			bracketed = true
			break
		}
		lo = hi
		hi *= 2
		if !isFinite(hi) {
			break
		}
	}
	if !bracketed {
		return Consensus[T]{}, &NoConvergenceError{Reason: "no bracket of the Mandel-Paule root"}
	}
	for range cmpBisectionSteps {
		mid := lo + (hi-lo)*0.5
		if mid <= lo || mid >= hi {
			break
		}
		if cmpMandelPauleF(values, uncertainties, mid, dof) > 0 {
			lo = mid
		} else {
			hi = mid
		}
	}
	return cmpConsensusFrom(values, uncertainties, lo+(hi-lo)*0.5)
}
