package gum

import "math"

func studentLogBeta(a float64) float64 {
	if a < 16 {
		return lnGamma(a) + lnGamma(0.5) - lnGamma(a+0.5)
	}
	r := 1 / a
	s := r * r
	l := -31.0/18432 + float64(s*691.0/180224)
	l = 17.0/14336 + float64(s*l)
	l = -1.0/640 + float64(s*l)
	l = 1.0/192 + float64(s*l)
	l = float64(r * (-0.125 + float64(s*l)))
	return float64(0.5*math.Log(math.Pi)) - (float64(0.5*math.Log(a)) + l)
}

// studentWide preserves the complement in the large-shape beta fraction.
type studentWide struct{ hi, lo float64 }

func (a studentWide) add(b studentWide) studentWide {
	s := a.hi + b.hi
	v := s - a.hi
	e := (a.hi - (s - v)) + (b.hi - v) + a.lo + b.lo
	return studentWide{s + e, e - ((s + e) - s)}
}
func (a studentWide) neg() studentWide              { return studentWide{-a.hi, -a.lo} }
func (a studentWide) sub(b studentWide) studentWide { return a.add(b.neg()) }
func (a studentWide) mul(b studentWide) studentWide {
	p := float64(a.hi * b.hi)
	e := float64(float64(math.FMA(a.hi, b.hi, -p)+float64(a.hi*b.lo)) + float64(a.lo*b.hi))
	return studentWide{p + e, e - ((p + e) - p)}
}

func (a studentWide) div(b studentWide) studentWide {
	q := a.hi / b.hi
	r := a.sub(b.mul(studentWide{q, 0}))
	return (studentWide{q, 0}).add(studentWide{(r.hi + r.lo) / b.hi, 0})
}

func studentFraction(av, bv, xv, yv float64) (float64, error) {
	one := studentWide{1, 0}
	a, b := studentWide{av, 0}, studentWide{bv, 0}
	x := studentWide{xv, 0}
	if xv > 0.5 {
		x = one.sub(studentWide{yv, 0})
	}
	c := one
	d := one.div(one.sub(a.add(b).mul(x).div(a.add(one))))
	h := d
	for i := 1; i <= 1000; i++ {
		m := studentWide{float64(i), 0}
		twice := m.add(m)
		first := m.mul(b.sub(m)).mul(x).div(a.add(twice).sub(one).mul(a.add(twice)))
		second := a.add(m).mul(a.add(b).add(m)).mul(x).neg().div(a.add(twice).mul(a.add(twice).add(one)))
		for _, coefficient := range []studentWide{first, second} {
			d = one.div(one.add(coefficient.mul(d)))
			c = one.add(coefficient.div(c))
			h = h.mul(d.mul(c))
		}
		if math.Abs(d.mul(c).sub(one).hi) <= 0x1p-52 {
			return h.hi, nil
		}
	}
	return 0, &NoConvergenceError{Reason: "incomplete beta fraction"}
}

func studentLogTail(t, nu float64) (float64, error) {
	if t <= 0 {
		return -math.Log(2), nil
	}
	a := nu * 0.5
	logRatio := float64(2*math.Log(t)) - math.Log(nu)
	var lx, ly float64
	if logRatio > 0 {
		lx = -logRatio - math.Log1p(math.Exp(-logRatio))
		ly = -math.Log1p(math.Exp(-logRatio))
	} else {
		lx = -math.Log1p(math.Exp(logRatio))
		ly = logRatio - math.Log1p(math.Exp(logRatio))
	}
	x, y := math.Exp(lx), math.Exp(ly)
	front := float64(float64(a*lx)+float64(0.5*ly)) - studentLogBeta(a)
	if x < (a+1)/(a+2.5) {
		f, err := studentFraction(a, 0.5, x, y)
		if err != nil {
			return 0, err
		}
		return front + math.Log(f) - math.Log(a) - math.Log(2), nil
	}
	f, err := studentFraction(0.5, a, y, x)
	if err != nil {
		return 0, err
	}
	return math.Log1p(-math.Exp(front+math.Log(f)+math.Log(2))) - math.Log(2), nil
}

func checkStudentNu[T Float](nu T) error {
	if !isFinite(nu) || nu <= 0 {
		return invalid("nu", "must be finite and positive")
	}
	return nil
}

// StudentTCdf returns F(t) with F(-|t|) = I_{nu/(nu+t²)}(nu/2,1/2)/2.
// Inputs and output are dimensionless. InvalidInputError names t for NaN,
// then nu for nonfinite or nonpositive nu; NoConvergenceError denotes beta failure.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_cdf.html
// Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func StudentTCdf[T Float](t, nu T) (T, error) {
	if isNaN(t) {
		return 0, invalid("t", "must not be NaN")
	}
	if err := checkStudentNu(nu); err != nil {
		return 0, err
	}
	if !isFinite(t) {
		if t < 0 {
			return value(T(0))
		}
		return value(T(1))
	}
	logTail, err := studentLogTail(math.Abs(float64(t)), float64(nu))
	if err != nil {
		return 0, err
	}
	tail := math.Exp(logTail)
	if t > 0 {
		return value(T(1 - tail))
	}
	return value(T(tail))
}

// StudentTQuantile solves F(t) = p in the smaller tail; all values are dimensionless.
// InvalidInputError names p outside finite (0,1), then nu outside finite positive
// values. NoValueError denotes overflow; NoConvergenceError denotes iteration failure.
// SVERIF contract (generated):
// Contract: Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_quantile.html
// Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
// Precision: arithmetic in T; Go math uses float64 then converts to T;
// the Student t solver uses float64. No Rust libm bit-identity claim.
// Example: Example_sverifNumerical in sverif_examples_test.go (float32 and float64).
func StudentTQuantile[T Float](p, nu T) (T, error) {
	if !isFinite(p) || p <= 0 || p >= 1 {
		return 0, invalid("p", "must be finite and strictly between zero and one")
	}
	if err := checkStudentNu(nu); err != nil {
		return 0, err
	}
	if math.Float64bits(float64(p)) == math.Float64bits(0.5) {
		return value(T(0))
	}
	q, n := float64(fmin(p, 1-p)), float64(nu)
	target := math.Log(q)
	largest := math.MaxFloat64
	if is32[T]() {
		largest = math.MaxFloat32
	}
	lo, hi, err := studentBracket(target, n, largest)
	if err != nil {
		return 0, err
	}
	t := float64(lo*0.5) + float64(hi*0.5)
	for range 200 {
		tail, err := studentLogTail(t, n)
		if err != nil {
			return 0, err
		}
		if tail > target {
			lo = t
		} else {
			hi = t
		}
		density := -studentLogBeta(n*0.5) - float64(0.5*math.Log(n)) - float64((float64(n*0.5)+0.5)*math.Log1p(t*t/n))
		newton := t + float64((tail-target)*math.Exp(tail-density))
		next := newton
		if !(newton > lo && newton < hi) {
			next = float64(lo*0.5) + float64(hi*0.5)
		}
		if math.Abs(next-t) <= 4*0x1p-52*t {
			if p < 0.5 {
				next = -next
			}
			return value(T(next))
		}
		t = next
	}
	return 0, &NoConvergenceError{Reason: "quantile iteration"}
}

func studentBracket(target, n, largest float64) (lower, upper float64, failure error) {
	lo, hi := 0.0, 1.0
	for {
		tail, err := studentLogTail(hi, n)
		if err != nil {
			return 0, 0, err
		}
		if tail <= target {
			break
		}
		lo = hi
		hi *= 4
		if hi > largest {
			hi = largest
			tail, err = studentLogTail(hi, n)
			if err != nil {
				return 0, 0, err
			}
			if tail > target {
				return 0, 0, &NoValueError{Reason: "quantile overflows"}
			}
			break
		}
	}
	return lo, hi, nil
}
