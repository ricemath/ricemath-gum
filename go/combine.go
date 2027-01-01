package gum

import "math"

func checkCU[T Float](c, u []T) error {
	if err := checkNotEmpty("c", c); err != nil {
		return err
	}
	if err := checkAllFinite("c", c); err != nil {
		return err
	}
	if err := checkLen("u", u, len(c)); err != nil {
		return err
	}
	return checkAllNonNegative("u", u)
}

func squareSize(name string, n int, reason string) (int, error) {
	if n < 0 || (n > 0 && n > int(^uint(0)>>1)/n) {
		return 0, invalid(name, reason)
	}
	return n * n, nil
}

func checkMatrix[T Float](name string, a []T, n int, diagonal func(T) bool, reason string) error {
	size, err := squareSize(name, n, "the matrix is too large")
	if err != nil {
		return err
	}
	if err := checkLen(name, a, size); err != nil {
		return err
	}
	if err := checkAllFinite(name, a); err != nil {
		return err
	}
	for i := range n {
		if !diagonal(a[i*n+i]) {
			return invalid(name, reason)
		}
		for j := i + 1; j < n; j++ {
			if a[i*n+j] != a[j*n+i] {
				return invalid(name, "the matrix must be symmetric")
			}
		}
	}
	return nil
}

func maxAbs[T Float](a []T) T {
	var m T
	for _, v := range a {
		m = fmax(m, abs(v))
	}
	return m
}

func quadraticForm[T Float](w func(int) T, e func(int, int) T, n int) (T, error) {
	var s, a T
	for i := range n {
		wi := w(i)
		for j := i; j < n; j++ {
			g := T(wi*w(j)) * e(i, j)
			if j > i {
				g = 2 * g
			}
			s += g
			a += abs(g)
		}
	}
	if s >= 0 {
		return s, nil
	}
	nn := fromF64[T](math.Min(float64(n), float64(math.MaxUint32)))
	if -s <= T(T(nn*nn)*epsilon[T]())*a {
		return 0, nil
	}
	return 0, &NoValueError{Reason: "the matrix gives a negative variance (it is not positive semidefinite)"}
}

// CombinedStandardUncertainty returns sqrt(sum (c_i*u_i)^2), in the output unit.
// InvalidInputError reports empty/nonfinite c or wrong-length/nonfinite/negative u,
// checked in that order. NoValueError reports an overflowing term or result.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CombinedStandardUncertainty[T Float](c, u []T) (T, error) {
	if err := checkCU(c, u); err != nil {
		return 0, err
	}
	var m T
	for i, ci := range c {
		m = fmax(m, T(abs(ci)*u[i]))
	}
	if _, err := value(m); err != nil {
		return 0, err
	}
	if m <= 0 {
		return 0, nil
	}
	var s T
	for i, ci := range c {
		t := T(abs(ci)*u[i]) / m
		s = T(t*t) + s
	}
	return value(m * sqrt(s))
}

// CombinedStandardUncertaintyCorrelated returns sqrt(sum c_i*c_j*u_i*u_j*r_ij),
// in the output unit. InvalidInputError checks c, u, then finite symmetric r with
// diagonal 1 and entries in [-1,1]. NoValueError reports negative variance beyond
// rounding tolerance or overflow. Matrices are row-major.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_correlated.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CombinedStandardUncertaintyCorrelated[T Float](c, u, r []T) (T, error) {
	if err := checkCU(c, u); err != nil {
		return 0, err
	}
	n := len(c)
	if err := checkMatrix("r", r, n, func(d T) bool { return d == 1 }, "each diagonal entry must be 1"); err != nil {
		return 0, err
	}
	for _, v := range r {
		if abs(v) > 1 {
			return 0, invalid("r", "each entry must be at least -1 and at most 1")
		}
	}
	term := func(i int) T { return c[i] * u[i] }
	var m T
	for i := range n {
		m = fmax(m, abs(term(i)))
	}
	if _, err := value(m); err != nil {
		return 0, err
	}
	if m <= 0 {
		return 0, nil
	}
	s, err := quadraticForm(func(i int) T { return term(i) / m }, func(i, j int) T { return r[i*n+j] }, n)
	if err != nil {
		return 0, err
	}
	return value(m * sqrt(s))
}

// CombinedStandardUncertaintyCovariance returns sqrt(sum c_i*c_j*v_ij), in the
// output unit. InvalidInputError checks nonempty finite c then finite symmetric
// row-major v with nonnegative diagonal. NoValueError reports negative variance
// beyond rounding tolerance or overflow. v has products of input units.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_covariance.html
// Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func CombinedStandardUncertaintyCovariance[T Float](c, v []T) (T, error) {
	if err := checkNotEmpty("c", c); err != nil {
		return 0, err
	}
	if err := checkAllFinite("c", c); err != nil {
		return 0, err
	}
	n := len(c)
	if err := checkMatrix("v", v, n, func(d T) bool { return d >= 0 }, "each diagonal entry must be at least 0"); err != nil {
		return 0, err
	}
	mc, mv := maxAbs(c), maxAbs(v)
	if mc <= 0 || mv <= 0 {
		return 0, nil
	}
	s, err := quadraticForm(func(i int) T { return c[i] / mc }, func(i, j int) T { return v[i*n+j] / mv }, n)
	if err != nil {
		return 0, err
	}
	return value(mc * T(sqrt(mv)*sqrt(s)))
}

func covarianceProduct[T Float](s, mi, mj, mv T) (T, error) {
	mantissa, exponent := 1.0, 0
	for _, factor := range [4]T{s, mi, mj, mv} {
		fraction, power := math.Frexp(float64(factor))
		mantissa *= fraction
		exponent += power
	}
	return value(fromF64[T](math.Ldexp(mantissa, exponent)))
}

func covarianceSum[T Float](ci, cj, v []T, mi, mj, mv T, diagonal bool) (T, error) {
	n := len(ci)
	var s T
	if mi <= 0 || mj <= 0 || mv <= 0 {
		return 0, nil
	}
	e := func(p, q int) T { return v[p*n+q] / mv }
	if diagonal {
		return quadraticForm(func(p int) T { return ci[p] / mi }, e, n)
	}
	for p, cp := range ci {
		var inner T
		for q, cq := range cj {
			inner = T(e(p, q)*(cq/mj)) + inner
		}
		s = T((cp/mi)*inner) + s
	}
	return s, nil
}

// OutputCovariance writes c*v*c^T to row-major out, in products of output units.
// InvalidInputError checks positive m, nonempty rectangular finite c, valid v,
// then out length. NoValueError reports negative variance beyond rounding
// tolerance or nonfinite results. c has m rows; v is symmetric with nonnegative diagonal.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.output_covariance.html
// Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/multivariate.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func OutputCovariance[T Float](c []T, m int, v, out []T) error {
	if m <= 0 {
		return invalid("m", "must be at least 1")
	}
	if err := checkNotEmpty("c", c); err != nil {
		return err
	}
	if len(c)%m != 0 {
		return invalid("c", "must have m complete rows")
	}
	if err := checkAllFinite("c", c); err != nil {
		return err
	}
	n := len(c) / m
	if err := checkMatrix("v", v, n, func(d T) bool { return d >= 0 }, "diagonal must be nonnegative"); err != nil {
		return err
	}
	size, err := squareSize("out", m, "matrix too large")
	if err != nil {
		return err
	}
	if err := checkLen("out", out, size); err != nil {
		return err
	}
	mv := maxAbs(v)
	for i := range m {
		ci := c[i*n : (i+1)*n]
		mi := maxAbs(ci)
		for j := i; j < m; j++ {
			cj := c[j*n : (j+1)*n]
			mj := maxAbs(cj)
			s, err := covarianceSum(ci, cj, v, mi, mj, mv, i == j)
			if err != nil {
				return err
			}
			entry, err := covarianceProduct(s, mi, mj, mv)
			if err != nil {
				return err
			}
			out[i*m+j], out[j*m+i] = entry, entry
		}
	}
	return nil
}

// OutputCorrelation converts row-major uy to dimensionless correlation in out.
// InvalidInputError checks positive m, finite symmetric m*m uy, then out length.
// NoValueError reports nonpositive diagonal or nonfinite correlation. Division
// uses the larger standard uncertainty first; diagonal entries are exactly one.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.output_correlation.html
// Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/multivariate.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func OutputCorrelation[T Float](uy []T, m int, out []T) error {
	if m <= 0 {
		return invalid("m", "must be at least 1")
	}
	if err := checkMatrix("u_y", uy, m, func(T) bool { return true }, "finite diagonal required"); err != nil {
		return err
	}
	if err := checkLen("out", out, len(uy)); err != nil {
		return err
	}
	for i := range m {
		if uy[i*m+i] <= 0 {
			return &NoValueError{Reason: "correlation requires positive variances"}
		}
	}
	for i := range m {
		si := sqrt(uy[i*m+i])
		for j := i; j < m; j++ {
			sj := sqrt(uy[j*m+j])
			entry := T(1)
			if i != j {
				var err error
				entry, err = value((uy[i*m+j] / fmax(si, sj)) / fmin(si, sj))
				if err != nil {
					return err
				}
			}
			out[i*m+j], out[j*m+i] = entry, entry
		}
	}
	return nil
}
