package gum

import (
	"math"
	"slices"
	"strconv"
	"strings"
)

// TypeA holds mean, sample deviation sqrt(S/(n-1)), uncertainty of the mean,
// and dimensionless n-1. All other fields have the observation unit; evaluation can fail.
// SVERIF contract (generated):
// Contract: summary.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: summary.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type TypeA[T Float] struct {
	Mean, StandardDeviation, StandardUncertainty, DegreesOfFreedom T
}

// McSummary holds mean, sqrt(S/(M-1)), and sampled coverage interval endpoints,
// all in the output unit. NewMcSummary reports invalid inputs or nonfinite results.
// SVERIF contract (generated):
// Contract: summary.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: summary.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type McSummary[T Float] struct {
	Mean, StandardUncertainty, SymmetricLow, SymmetricHigh, ShortestLow, ShortestHigh T
}

// Validation compares absolute endpoint differences to delta=10^l/2,
// all in the output unit. NewGumValidation reports domain or arithmetic errors.
// SVERIF contract (generated):
// Contract: summary.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: summary.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type Validation[T Float] struct {
	DLow, DHigh, Delta T
	Passed             bool
}

// TypeAEvaluation computes mean, sqrt(S/(n-1)), and deviation/sqrt(n) in the
// observation unit, preserving order. InvalidInputError names values for invalid
// count or nonfinite entries; nonfinite arithmetic gives NoValueError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.type_a_evaluation.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_a.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeAEvaluation[T Float](values []T) (TypeA[T], error) {
	n, err := observationCount("values", values)
	if err != nil {
		return TypeA[T]{}, err
	}
	return evaluateObservations(values, n)
}

// TypeACovarianceOfMeans computes sum((x-mx)(y-my))/(n(n-1)), in the product
// of the input units. InvalidInputError checks x then y; arithmetic can give NoValueError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.type_a_covariance_of_means.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_a.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeACovarianceOfMeans[T Float](x, y []T) (T, error) {
	n, err := pairedCount(x, y)
	if err != nil {
		return 0, err
	}
	mx, err := value(summarySum(len(x), func(i int) T { return x[i] }) / T(n))
	if err != nil {
		return 0, err
	}
	my, err := value(summarySum(len(y), func(i int) T { return y[i] }) / T(n))
	if err != nil {
		return 0, err
	}
	return covarianceOfMeans(x, y, mx, my, n)
}

// TypeACorrelation computes covariance/(ux*uy), clamped to [-1,1], dimensionless.
// InvalidInputError checks x then y; zero uncertainty or nonfinite results give NoValueError.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.type_a_correlation.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_a.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func TypeACorrelation[T Float](x, y []T) (T, error) {
	n, err := pairedCount(x, y)
	if err != nil {
		return 0, err
	}
	a, err := evaluateObservations(x, n)
	if err != nil {
		return 0, err
	}
	b, err := evaluateObservations(y, n)
	if err != nil {
		return 0, err
	}
	if a.StandardUncertainty <= 0 || b.StandardUncertainty <= 0 {
		return 0, &NoValueError{Reason: "a mean has zero uncertainty"}
	}
	denominator := a.StandardUncertainty * b.StandardUncertainty
	c, err := covarianceOfMeans(x, y, a.Mean, b.Mean, n)
	if err != nil {
		return 0, err
	}
	r, err := value(c / denominator)
	if err != nil {
		return 0, err
	}
	return fmin(fmax(r, -1), 1), nil
}

func observationCount[T Float](name string, x []T) (int, error) {
	if int64(len(x)) > math.MaxUint32 {
		return 0, invalid(name, "too many observations")
	}
	if len(x) < 2 {
		return 0, invalid(name, "at least two observations required")
	}
	if err := checkAllFinite(name, x); err != nil {
		return 0, err
	}
	return int(len(x)), nil
}

func pairedCount[T Float](x, y []T) (int, error) {
	n, err := observationCount("x", x)
	if err != nil {
		return 0, err
	}
	if err := checkLen("y", y, len(x)); err != nil {
		return 0, err
	}
	if err := checkAllFinite("y", y); err != nil {
		return 0, err
	}
	return n, nil
}

func evaluateObservations[T Float](x []T, n int) (TypeA[T], error) {
	mean, err := value(summarySum(len(x), func(i int) T { return x[i] }) / T(n))
	if err != nil {
		return TypeA[T]{}, err
	}
	squares := summarySum(len(x), func(i int) T { d := x[i] - mean; return d * d })
	sd, err := value(sqrt(squares / T(n-1)))
	if err != nil {
		return TypeA[T]{}, err
	}
	u, err := value(sd / sqrt(T(n)))
	if err != nil {
		return TypeA[T]{}, err
	}
	return TypeA[T]{Mean: mean, StandardDeviation: sd, StandardUncertainty: u, DegreesOfFreedom: T(n - 1)}, nil
}

func covarianceOfMeans[T Float](x, y []T, mx, my T, n int) (T, error) {
	return value(summarySum(len(x), func(i int) T { return (x[i] - mx) * (y[i] - my) }) / T(T(n)*T(n-1)))
}

// summarySum is the Neumaier compensated sum, with each addition rounded in T.
func summarySum[T Float](n int, term func(int) T) T {
	var sum, compensation T
	for i := 0; i < n; i++ {
		v := term(i)
		next := sum + v
		var lost T
		if abs(sum) >= abs(v) {
			lost = (sum - next) + v
		} else {
			lost = (v - next) + sum
		}
		compensation += lost
		sum = next
	}
	return sum + compensation
}

// NewMcSummary sorts values in place, computes compensated mean and sqrt(S/(M-1)),
// and selects endpoints separated by q=floor(p*M+1/2), all in the output unit.
// InvalidInputError checks finite values, p in (0,1), then count sufficiency;
// nonfinite arithmetic gives NoValueError. Equal shortest widths choose the first.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_summary.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/summary.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func NewMcSummary[T Float](values []T, p T) (McSummary[T], error) {
	if err := checkAllFinite("values", values); err != nil {
		return McSummary[T]{}, err
	}
	if !isFinite(p) || p <= 0 || p >= 1 {
		return McSummary[T]{}, invalid("p", "must be finite and in (0, 1)")
	}
	if int64(len(values)) > math.MaxUint32 {
		return McSummary[T]{}, invalid("values", "too many values")
	}
	q, r, err := summaryCoverageCounts(len(values), float64(p))
	if err != nil {
		return McSummary[T]{}, err
	}
	slices.Sort(values)
	a, err := evaluateObservations(values, len(values))
	if err != nil {
		return McSummary[T]{}, err
	}
	best := 0
	width := values[q] - values[0]
	for i := 1; i < len(values)-q; i++ {
		w := values[i+q] - values[i]
		if w < width {
			width = w
			best = i
		}
	}
	return McSummary[T]{Mean: a.Mean, StandardUncertainty: a.StandardDeviation, SymmetricLow: values[r-1], SymmetricHigh: values[r+q-1], ShortestLow: values[best], ShortestHigh: values[best+q]}, nil
}

func summaryCoverageCounts(m int, p float64) (coverCount, lowRank int, failure error) {
	q := int(math.Floor(p*float64(m) + 0.5))
	gap := m - q
	r := gap/2 + gap%2
	if q < 1 || q > m || r < 1 || r+q > m {
		return 0, 0, invalid("values", "too few values for p")
	}
	return q, r, nil
}

// NewGumValidation compares |y-U-low| and |y+U-high| with delta=10^l/2, where
// rounding uMc to significantDigits gives c*10^l. All quantities share one unit.
// InvalidInputError checks y, u_expanded, low, high, u_mc, significant_digits in
// order; nonfinite differences give NoValueError. Digits must be in 1..6.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.gum_validation.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/gum_validation.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func NewGumValidation[T Float](y, uExpanded, low, high, uMc T, significantDigits uint32) (Validation[T], error) {
	for _, c := range []struct {
		ok   bool
		name string
	}{
		{isFinite(y), "y"},
		{isFinite(uExpanded) && uExpanded >= 0, "u_expanded"},
		{isFinite(low), "low"},
		{isFinite(high) && high >= low, "high"},
		{isFinite(uMc) && uMc > 0, "u_mc"},
		{significantDigits >= 1 && significantDigits <= 6, "significant_digits"},
	} {
		if !c.ok {
			return Validation[T]{}, invalid(c.name, "outside the argument domain")
		}
	}
	text := strconv.FormatFloat(float64(uMc), 'e', int(significantDigits-1), 64)
	exponent, err := strconv.ParseInt(text[strings.LastIndexByte(text, 'e')+1:], 10, 32)
	if err != nil {
		return Validation[T]{}, &NoValueError{Reason: "format failed"}
	}
	delta := T(0.5 * math.Pow(10, float64(exponent)-float64(significantDigits-1)))
	dl, err := value(abs(y - uExpanded - low))
	if err != nil {
		return Validation[T]{}, err
	}
	dh, err := value(abs(y + uExpanded - high))
	if err != nil {
		return Validation[T]{}, err
	}
	return Validation[T]{DLow: dl, DHigh: dh, Delta: delta, Passed: dl <= delta && dh <= delta}, nil
}

func multivariateShape[T Float](values []T, m int) (trials, cells int, failure error) {
	if err := checkAllFinite("values", values); err != nil {
		return 0, 0, err
	}
	if m <= 0 || len(values)%m != 0 {
		return 0, 0, invalid("m", "must be positive and divide values.len()")
	}
	n := len(values) / m
	if int64(n) > math.MaxUint32 {
		return 0, 0, invalid("values", "too many trials")
	}
	if n < 2 {
		return 0, 0, invalid("values", "at least two trials required")
	}
	if m > int(^uint(0)>>1)/m {
		return 0, 0, invalid("m", "matrix length overflow")
	}
	return int(n), m * m, nil
}

// McMultivariateSummary writes compensated column means and unbiased covariance
// sum((yi-mean_i)(yj-mean_j))/(n-1), in output units and their products.
// InvalidInputError checks values, m, estimate length, covariance length in order;
// nonfinite results give NoValueError. Values are row-major trials.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_multivariate_summary.html
// Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/mc_multivariate.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func McMultivariateSummary[T Float](values []T, m int, estimate, covariance []T) error {
	n, mm, err := multivariateShape(values, m)
	if err != nil {
		return err
	}
	if err := checkLen("estimate", estimate, m); err != nil {
		return err
	}
	if err := checkLen("covariance", covariance, mm); err != nil {
		return err
	}
	for i := range estimate {
		e, err := value(summarySum(int(n), func(k int) T { return values[k*m+i] }) / T(n))
		if err != nil {
			return err
		}
		estimate[i] = e
	}
	for ij := range covariance {
		i, j := ij/m, ij%m
		c, err := value(summarySum(int(n), func(k int) T { return (values[k*m+i] - estimate[i]) * (values[k*m+j] - estimate[j]) }) / T(n-1))
		if err != nil {
			return err
		}
		covariance[ij] = c
	}
	return nil
}

func summaryRegionInputs[T Float](values []T, m int, estimate, covariance []T, p T, work []T) (trials, cells int, failure error) {
	n, mm, err := multivariateShape(values, m)
	if err != nil {
		return 0, 0, err
	}
	if err := checkLen("estimate", estimate, m); err != nil {
		return 0, 0, err
	}
	if err := checkAllFinite("estimate", estimate); err != nil {
		return 0, 0, err
	}
	if err := checkLen("covariance", covariance, mm); err != nil {
		return 0, 0, err
	}
	if err := checkAllFinite("covariance", covariance); err != nil {
		return 0, 0, err
	}
	if !isFinite(p) || p <= 0 || p >= 1 {
		return 0, 0, invalid("p", "must be finite and in (0, 1)")
	}
	if mm > int(^uint(0)>>1)-int(n) {
		return 0, 0, invalid("work", "length overflow")
	}
	if err := checkLen("work", work, mm+int(n)); err != nil {
		return 0, 0, err
	}
	return n, mm, nil
}

func summaryCholesky[T Float](m int, covariance, lower []T) error {
	for i := 0; i < m; i++ {
		for j := 0; j <= i; j++ {
			sum := summarySum(j, func(k int) T { return lower[i*m+k] * lower[j*m+k] })
			pivot, err := value(covariance[i*m+j] - sum)
			if err != nil {
				return err
			}
			if i == j && pivot <= 0 {
				return &NoValueError{Reason: "covariance is not positive definite"}
			}
			v := sqrt(pivot)
			if i != j {
				v = pivot / lower[j*m+j]
			}
			v, err = value(v)
			if err != nil {
				return err
			}
			lower[i*m+j] = v
		}
	}
	return nil
}

func summaryDistance[T Float](row, estimate, lower []T, m int) (T, error) {
	var square T
	for i := 0; i < m; i++ {
		sum := summarySum(i, func(j int) T { return lower[i*m+j] * lower[j+1] })
		z, err := value((row[i] - estimate[i] - sum) / lower[i*m+i])
		if err != nil {
			return 0, err
		}
		if i+1 < m {
			lower[i+1] = z
		}
		square = T(z*z) + square
	}
	return value(square)
}

// McCoverageRegionFactor returns sqrt of the squared Mahalanobis distance at
// rank floor(p*n+1/2), dimensionless. Work has m*m+n entries; covariance's lower
// triangle supplies the Cholesky factor. InvalidInputError checks values, m,
// estimate, covariance, p, work, then rank; nonpositive pivots or nonfinite
// arithmetic give NoValueError. Scratch contents need not be initialized.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_coverage_region_factor.html
// Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/mc_multivariate.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func McCoverageRegionFactor[T Float](values []T, m int, estimate, covariance []T, p T, work []T) (T, error) {
	n, mm, err := summaryRegionInputs(values, m, estimate, covariance, p, work)
	if err != nil {
		return 0, err
	}
	q := int(math.Floor(float64(p)*float64(n) + 0.5))
	if q < 1 || q > int(n) {
		return 0, invalid("values", "too few values for p")
	}
	lower, distances := work[:mm], work[mm:]
	if err := summaryCholesky(m, covariance, lower); err != nil {
		return 0, err
	}
	for k := range distances {
		d, err := summaryDistance(values[k*m:(k+1)*m], estimate, lower, m)
		if err != nil {
			return 0, err
		}
		distances[k] = d
	}
	slices.Sort(distances)
	return value(sqrt(distances[q-1]))
}
