package gum

import "math"

// McResult holds a summary of Y=f(X), dimensionless trial/batch counts, and delta=0.5*10^(floor(log10(u))-digits+1) in output units. MonteCarloAdaptive reports errors.
// SVERIF contract (generated):
// Contract: monte_carlo.go enclosing type and member descriptions; units follow that type.
// Citation: project-defined API/algebra; source: monte_carlo.go; locator: declaration; read: direct.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifHelpers in sverif_examples_test.go (float32 and float64).
type McResult[T Float] struct {
	Summary            McSummary[T]
	Trials, Batches    int
	NumericalTolerance T
}

func mcCheck[T Float](inputs []Distribution[T], p T, x []T) error {
	if err := firstInputError(checkNotEmpty("inputs", inputs), checkLen("x", x, len(inputs))); err != nil {
		return err
	}
	if !isFinite(p) || p <= 0 || p >= 1 {
		return invalid("p", "must be finite and in (0, 1)")
	}
	return nil
}

func mcTrials[T Float](model Model[Plain[T]], inputs []Distribution[T], rng RandomSource, x, values []T) error {
	work := make([]Plain[T], len(x))
	for j := range values {
		for i, d := range inputs {
			v, err := Sample(d, rng)
			if err != nil {
				return err
			}
			x[i] = v
			work[i].V = v
		}
		y, err := value(model.Eval(work).V)
		if err != nil {
			return err
		}
		values[j] = y
	}
	return nil
}

// MonteCarloFixed samples independent X, evaluates Y=f(X), and summarizes len(values) trials. Summary fields have output units. InvalidInputError names inputs, x, p, distribution fields, then values; NoValueError reports nonfinite samples/model/statistics; NoConvergenceError reports sampler failure.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_fixed.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func MonteCarloFixed[T Float](model Model[Plain[T]], inputs []Distribution[T], rng RandomSource, p T, x, values []T) (McSummary[T], error) {
	var s McSummary[T]
	if err := mcCheck(inputs, p, x); err != nil {
		return s, err
	}
	if err := mcTrials(model, inputs, rng, x, values); err != nil {
		return s, err
	}
	return NewMcSummary(values, p)
}

func mcCholesky[T Float](v []T, n int, l []T) error {
	var top T
	for i := range n {
		top = fmax(top, v[i*n+i])
	}
	tol := T(T(n)*epsilon[T]()) * top
	for j := range n {
		pivot := v[j*n+j]
		for k := 0; k < j; k++ {
			pivot -= T(l[j*n+k] * l[j*n+k])
		}
		if pivot < -tol {
			return &NoValueError{Reason: "the covariance matrix is not positive semidefinite"}
		}
		zero := pivot <= tol
		var root T
		if !zero {
			root = sqrt(pivot)
		}
		l[j*n+j] = root
		for i := j + 1; i < n; i++ {
			s := v[i*n+j]
			for k := 0; k < j; k++ {
				s -= T(l[i*n+k] * l[j*n+k])
			}
			l[i*n+j] = 0
			if !zero {
				l[i*n+j] = s / root
			}
		}
		for i := 0; i < j; i++ {
			l[i*n+j] = 0
		}
	}
	return nil
}

func mcCorrelatedCheck[T Float](mean, v []T, p T, work []T) (int, error) {
	if err := firstInputError(checkNotEmpty("mean", mean), checkAllFinite("mean", mean)); err != nil {
		return 0, err
	}
	n := len(mean)
	nn, err := squareSize("v", n, "too long")
	if err != nil {
		return 0, err
	}
	if err := firstInputError(checkLen("v", v, nn), checkAllFinite("v", v)); err != nil {
		return 0, err
	}
	for i := range n {
		for j := 0; j < i; j++ {
			if math.Float64bits(float64(v[i*n+j])) != math.Float64bits(float64(v[j*n+i])) {
				return 0, invalid("v", "must be symmetric")
			}
		}
	}
	for i := range n {
		if v[i*n+i] < 0 {
			return 0, invalid("v", "the diagonal must be at least 0")
		}
	}
	if !isFinite(p) || p <= 0 || p >= 1 {
		return 0, invalid("p", "must be finite and in (0, 1)")
	}
	if len(work) < nn || (len(work)-nn)/2 < n {
		return 0, invalid("work", "must hold n * n + 2 n values")
	}
	if uint64(n) > math.MaxUint32 {
		return 0, invalid("mean", "too long")
	}
	return nn, nil
}

// MonteCarloFixedCorrelated uses X=mean+L Z, L L^T=v, and summarizes Y=f(X). Mean has input units, v squared input units, and summary fields output units. InvalidInputError names mean, v, p, work, then values. NoValueError reports a negative Cholesky pivot beyond n eps max(v_ii), or nonfinite model/statistics.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_fixed_correlated.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/mc_correlated.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func MonteCarloFixedCorrelated[T Float](model Model[Plain[T]], mean, v []T, rng RandomSource, p T, work, values []T) (McSummary[T], error) {
	var summary McSummary[T]
	nn, err := mcCorrelatedCheck(mean, v, p, work)
	if err != nil {
		return summary, err
	}
	n := len(mean)
	l, z, x := work[:nn], work[nn:nn+n], work[nn+n:nn+2*n]
	if choleskyErr := mcCholesky(v, n, l); choleskyErr != nil {
		return summary, choleskyErr
	}
	plain := make([]Plain[T], n)
	unit := NewNormal[T](0, 1)
	for j := range values {
		for i := range z {
			z[i], err = Sample(unit, rng)
			if err != nil {
				return summary, err
			}
		}
		for i := range x {
			s := mean[i]
			for k := 0; k <= i; k++ {
				s += T(l[i*n+k] * z[k])
			}
			x[i] = s
			plain[i].V = s
		}
		values[j], err = value(model.Eval(plain).V)
		if err != nil {
			return summary, err
		}
	}
	return NewMcSummary(values, p)
}

func mcFull() error { return &NoConvergenceError{Reason: "buffer cannot hold another complete batch"} }

func mcTolerance[T Float](values []T, digits uint32) (T, error) {
	if uint64(len(values)) > math.MaxUint32 {
		return 0, invalid("values", "too many values")
	}
	n := len(values)
	mean, err := value(summarySum(n, func(i int) T { return values[i] }) / T(n))
	if err != nil {
		return 0, err
	}
	squares := summarySum(n, func(i int) T { d := values[i] - mean; return d * d })
	u, err := value(sqrt(squares / T(n-1)))
	if err != nil {
		return 0, err
	}
	if u <= 0 {
		return 0, nil
	}
	var e int32
	for powi(10.0, e) > float64(u) {
		e--
	}
	for powi(10.0, e+1) <= float64(u) {
		e++
	}
	return T(0.5 * math.Pow(10, float64(e)-float64(digits)+1)), nil
}

func mcStable[T Float](squares [4]T, h int, delta T) bool {
	divisor := T(T(h-1) * T(h))
	for _, s := range squares {
		if sd := T(2 * sqrt(s/divisor)); sd > delta || isNaN(sd) {
			return false
		}
	}
	return true
}

// MonteCarloAdaptive repeats batches m=10000 c, m(1-p)>=100, until twice the standard errors of mean, u and symmetric ends are <= delta. Statistics/delta have output units. InvalidInputError follows MonteCarloFixed, plus significant_digits outside 1..15; NoValueError reports nonfinite results; NoConvergenceError reports a full buffer or sampler failure.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_adaptive.html
// Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func MonteCarloAdaptive[T Float](model Model[Plain[T]], inputs []Distribution[T], rng RandomSource, p T, significantDigits uint32, x, values []T) (McResult[T], error) {
	var result McResult[T]
	if err := mcCheck(inputs, p, x); err != nil {
		return result, err
	}
	if significantDigits < 1 || significantDigits > 15 {
		return result, invalid("significant_digits", "must be from 1 to 15")
	}
	m := 10000
	for T(T(m)*T(1-p)) < 100 {
		if uint64(m)+10000 > math.MaxUint32 {
			return result, mcFull()
		}
		m += 10000
		if m > len(values) {
			return result, mcFull()
		}
	}
	var means, squares [4]T
	h, end := 0, 0
	for {
		if m > len(values)-end {
			return result, mcFull()
		}
		batch := values[end : end+m]
		end += m
		if err := mcTrials(model, inputs, rng, x, batch); err != nil {
			return result, err
		}
		s, err := NewMcSummary(batch, p)
		if err != nil {
			return result, err
		}
		h++
		for i, q := range [4]T{s.Mean, s.StandardUncertainty, s.SymmetricLow, s.SymmetricHigh} {
			d := q - means[i]
			means[i] += d / T(h)
			squares[i] += T(d * T(q-means[i]))
		}
		if h < 2 {
			continue
		}
		all := values[:end]
		delta, err := mcTolerance(all, significantDigits)
		if err != nil {
			return result, err
		}
		if mcStable(squares, h, delta) {
			s, err = NewMcSummary(all, p)
			if err != nil {
				return result, err
			}
			return McResult[T]{Summary: s, Trials: end, Batches: h, NumericalTolerance: delta}, nil
		}
	}
}
