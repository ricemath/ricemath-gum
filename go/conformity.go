package gum

import "math"

// Decision is the outcome of a conformity decision.
type Decision int

const (
	// Accept means the item conforms by the rule.
	Accept Decision = iota
	// Reject means the item does not conform by the rule.
	Reject
)

// DecisionRuleKind selects a decision rule.
type DecisionRuleKind int

const (
	// SimpleAcceptance accepts when lower <= y <= upper.
	SimpleAcceptance DecisionRuleKind = iota
	// GuardBand accepts when lower+w <= y <= upper-w.
	GuardBand
	// MinProbability accepts when the conformity probability is at least the value.
	MinProbability
)

// DecisionRule is a rule for ConformityDecision; Value is w or the minimum probability.
type DecisionRule[T Float] struct {
	Kind  DecisionRuleKind
	Value T
}

// DecisionResult holds the outcome and the conformity probability from N(y, u²).
type DecisionResult[T Float] struct {
	Decision    Decision
	Probability T
}

func confCdf[T Float](x, nu T) (T, error) {
	if isFinite(nu) {
		return StudentTCdf(x, nu)
	}
	return NormalCdf(x)
}

func confPositive[T Float](name string, v T) error {
	if isFinite(v) && v > 0 {
		return nil
	}
	return invalid(name, "must be finite and greater than 0")
}

func confLimits[T Float](lower, upper T) error {
	if isNaN(lower) || isNaN(upper) || lower >= upper {
		return invalid("lower", "limits must not be NaN and lower must be below upper")
	}
	return nil
}

func confProbability[T Float](name string, p T) error {
	if !isFinite(p) || p <= 0 || p >= 1 {
		return invalid(name, "must be finite and strictly between 0 and 1")
	}
	return nil
}

func confBetween[T Float](a, b, nu T) (T, error) {
	var p T
	if a >= 0 {
		x, err := confCdf(-a, nu)
		if err != nil {
			return 0, err
		}
		y, err := confCdf(-b, nu)
		if err != nil {
			return 0, err
		}
		p = x - y
	} else {
		x, err := confCdf(b, nu)
		if err != nil {
			return 0, err
		}
		y, err := confCdf(a, nu)
		if err != nil {
			return 0, err
		}
		p = x - y
	}
	return fmax(p, 0), nil
}

func confCheckYU[T Float](y, u, nu, lower, upper T) error {
	if !isFinite(y) {
		return invalid("y", "must be finite")
	}
	if err := confPositive("u", u); err != nil {
		return err
	}
	if isNaN(nu) || nu <= 0 {
		return invalid("nu", "must be greater than 0 (infinity gives the normal)")
	}
	return confLimits(lower, upper)
}

// ConformityProbability returns P(lower <= true value <= upper) for N(y,u²), or the
// scaled Student t with nu degrees of freedom (nu = +Inf is normal). Units of y, u,
// lower, upper agree; the result is a probability. Absent limits are -Inf and +Inf.
// Errors: InvalidInputError named y, u, nu or lower.
func ConformityProbability[T Float](y, u, nu, lower, upper T) (T, error) {
	if err := confCheckYU(y, u, nu, lower, upper); err != nil {
		return 0, err
	}
	p, err := confBetween((lower-y)/u, (upper-y)/u, nu)
	if err != nil {
		return 0, err
	}
	return value(p)
}

// NonconformanceProbability returns the probability outside the tolerance, from the tails.
// Arguments and errors are those of ConformityProbability.
func NonconformanceProbability[T Float](y, u, nu, lower, upper T) (T, error) {
	if err := confCheckYU(y, u, nu, lower, upper); err != nil {
		return 0, err
	}
	a, err := confCdf((lower-y)/u, nu)
	if err != nil {
		return 0, err
	}
	b, err := confCdf(-(upper-y)/u, nu)
	if err != nil {
		return 0, err
	}
	return value(a + b)
}

func confUpperRoot[T Float](lower, upper, u, p T) (T, error) {
	lo := (lower + upper) * 0.5
	hi := upper + 50*u
	for range 400 {
		mid := (lo + hi) * 0.5
		if mid <= lo || mid >= hi {
			break
		}
		c, err := ConformityProbability(mid, u, T(math.Inf(1)), lower, upper)
		if err != nil {
			return 0, err
		}
		if c >= p {
			lo = mid
		} else {
			hi = mid
		}
	}
	return lo, nil
}

// AcceptanceLimits returns the interval (aLower, aUpper) of measured values whose
// normal conformity probability is at least minProbability. Same unit as the inputs.
// Errors: InvalidInputError named lower, u or min_probability; NoValueError when no
// value reaches minProbability.
func AcceptanceLimits[T Float](lower, upper, u, minProbability T) (aLower, aUpper T, err error) {
	inf := T(math.Inf(1))
	if err = confLimits(lower, upper); err != nil {
		return
	}
	if err = confPositive("u", u); err != nil {
		return
	}
	if err = confProbability("min_probability", minProbability); err != nil {
		return
	}
	z, err := NormalQuantile(minProbability)
	if err != nil {
		return 0, 0, err
	}
	switch {
	case !isFinite(lower) && !isFinite(upper):
		return -inf, inf, nil
	case !isFinite(lower):
		aUpper, err = value(upper - z*u)
		return -inf, aUpper, err
	case !isFinite(upper):
		aLower, err = value(lower + z*u)
		return aLower, inf, err
	}
	mid := (lower + upper) * 0.5
	c, err := ConformityProbability(mid, u, inf, lower, upper)
	if err != nil {
		return 0, 0, err
	}
	if c < minProbability {
		return 0, 0, &NoValueError{Reason: "no measured value reaches the minimum probability"}
	}
	aUpper, err = confUpperRoot(lower, upper, u, minProbability)
	if err != nil {
		return 0, 0, err
	}
	return lower + upper - aUpper, aUpper, nil
}

// GuardBandSimple returns w = multiplier * expandedUncertainty in the unit of the measurand.
// Errors: InvalidInputError named expanded_uncertainty or multiplier.
func GuardBandSimple[T Float](expandedUncertainty, multiplier T) (T, error) {
	if !isFinite(expandedUncertainty) || expandedUncertainty < 0 {
		return 0, invalid("expanded_uncertainty", "must be finite and at least 0")
	}
	if !isFinite(multiplier) {
		return 0, invalid("multiplier", "must be finite")
	}
	return value(multiplier * expandedUncertainty)
}

// AcceptanceLimitsGuarded returns (lower+w, upper-w). Errors: InvalidInputError named
// lower, or w (not finite, or no acceptance interval is left).
func AcceptanceLimitsGuarded[T Float](lower, upper, w T) (aLower, aUpper T, err error) {
	if err = confLimits(lower, upper); err != nil {
		return
	}
	if !isFinite(w) {
		return 0, 0, invalid("w", "must be finite")
	}
	aLower, aUpper = lower+w, upper-w
	if aLower > aUpper {
		return 0, 0, invalid("w", "the guard band leaves no acceptance interval")
	}
	return aLower, aUpper, nil
}

// ConformityDecision decides accept or reject by a rule and gives the normal conformity
// probability. Errors: those of ConformityProbability, and w or p for the rule.
func ConformityDecision[T Float](y, u, lower, upper T, rule DecisionRule[T]) (DecisionResult[T], error) {
	prob, err := ConformityProbability(y, u, T(math.Inf(1)), lower, upper)
	if err != nil {
		return DecisionResult[T]{}, err
	}
	var accept bool
	switch rule.Kind {
	case SimpleAcceptance:
		accept = lower <= y && y <= upper
	case GuardBand:
		if !isFinite(rule.Value) {
			return DecisionResult[T]{}, invalid("w", "must be finite")
		}
		accept = lower+rule.Value <= y && y <= upper-rule.Value
	case MinProbability:
		if err := confProbability("p", rule.Value); err != nil {
			return DecisionResult[T]{}, err
		}
		accept = prob >= rule.Value
	default:
		return DecisionResult[T]{}, invalid("rule", "unknown decision rule")
	}
	d := Reject
	if accept {
		d = Accept
	}
	return DecisionResult[T]{Decision: d, Probability: prob}, nil
}

func confFiniteLimits[T Float](lower, upper T) error {
	if !isFinite(lower) || !isFinite(upper) || lower >= upper {
		return invalid("lower", "limits must be finite and lower below upper")
	}
	return nil
}

// MeasurementCapabilityIndex returns (upper-lower)/(4u). Errors: InvalidInputError named lower or u.
func MeasurementCapabilityIndex[T Float](lower, upper, u T) (T, error) {
	if err := confFiniteLimits(lower, upper); err != nil {
		return 0, err
	}
	if err := confPositive("u", u); err != nil {
		return 0, err
	}
	return value((upper - lower) / (4 * u))
}

// TestUncertaintyRatio returns (upper-lower)/(2U). Errors: InvalidInputError named lower or expanded_uncertainty.
func TestUncertaintyRatio[T Float](lower, upper, expandedUncertainty T) (T, error) {
	if err := confFiniteLimits(lower, upper); err != nil {
		return 0, err
	}
	if err := confPositive("expanded_uncertainty", expandedUncertainty); err != nil {
		return 0, err
	}
	return value((upper - lower) / (2 * expandedUncertainty))
}

const confMaxPanels = 2_000_000.0

var (
	confNodes = [8]float64{
		0.09501250983763744,
		0.2816035507792589,
		0.45801677765722737,
		0.6178762444026438,
		0.755404408355003,
		0.8656312023878318,
		0.9445750230732326,
		0.9894009349916499,
	}
	confWeights = [8]float64{
		0.1894506104550685,
		0.18260341504492358,
		0.16915651939500254,
		0.14959598881657674,
		0.12462897125553388,
		0.09515851168249279,
		0.062253523938647894,
		0.027152459411754096,
	}
)

func confRejected[T Float](eta, aLower, aUpper, uM T) T {
	a, errA := NormalCdf((aLower - eta) / uM)
	b, errB := NormalCdf(-(aUpper - eta) / uM)
	if errA != nil || errB != nil {
		return T(math.NaN())
	}
	return a + b
}

func confAccepted[T Float](eta, aLower, aUpper, uM T) T {
	p, err := confBetween((aLower-eta)/uM, (aUpper-eta)/uM, T(math.Inf(1)))
	if err != nil {
		return T(math.NaN())
	}
	return p
}

func confPanels[T Float](from, to, h T, g0, f func(T) T) (T, error) {
	if to <= from {
		return 0, nil
	}
	count := math.Ceil(float64((to - from) / h))
	if count > confMaxPanels {
		return 0, &NoValueError{Reason: "the risk integral needs too many panels (u_m is too small for u0)"}
	}
	n := T(math.Max(count, 1))
	width := (to - from) / n
	var total T
	for k := T(0); k < n; k++ {
		center := from + (k+0.5)*width
		half := width * 0.5
		var sum T
		for i, x := range confNodes {
			d := half * T(x)
			p, m := center+d, center-d
			sum += T(confWeights[i]) * (g0(p)*f(p) + g0(m)*f(m))
		}
		total += sum * half
	}
	return total, nil
}

func confRisk[T Float](y0, u0, lower, upper, aLower, aUpper, uM T, inside bool) (T, error) {
	if !isFinite(y0) {
		return 0, invalid("y0", "must be finite")
	}
	if err := confPositive("u0", u0); err != nil {
		return 0, err
	}
	if err := confLimits(lower, upper); err != nil {
		return 0, err
	}
	if isNaN(aLower) || isNaN(aUpper) || aLower > aUpper {
		return 0, invalid("a_lower", "limits must not be NaN and a_lower must not exceed a_upper")
	}
	if err := confPositive("u_m", uM); err != nil {
		return 0, err
	}
	norm := 1 / (u0 * sqrt(2*T(math.Pi)))
	g0 := func(eta T) T {
		z := (eta - y0) / u0
		return norm * exp(-(z*z)*0.5)
	}
	h := fmin(u0, uM)
	span := 10 * u0
	rLo, rHi := y0-span, y0+span
	var total T
	if inside {
		f := func(eta T) T { return confRejected(eta, aLower, aUpper, uM) }
		t, err := confPanels(fmax(lower, rLo), fmin(upper, rHi), h, g0, f)
		if err != nil {
			return 0, err
		}
		total = t
	} else {
		f := func(eta T) T { return confAccepted(eta, aLower, aUpper, uM) }
		a, err := confPanels(rLo, fmin(lower, rHi), h, g0, f)
		if err != nil {
			return 0, err
		}
		b, err := confPanels(fmax(upper, rLo), rHi, h, g0, f)
		if err != nil {
			return 0, err
		}
		total = a + b
	}
	return value(total)
}

// ConsumerRisk returns the probability that an accepted item is out of tolerance, for a
// normal prior N(y0,u0²) and a measurement with standard uncertainty uM. Errors:
// InvalidInputError named y0, u0, lower, a_lower or u_m; NoValueError when the integral
// needs more than two million panels.
func ConsumerRisk[T Float](y0, u0, lower, upper, aLower, aUpper, uM T) (T, error) {
	return confRisk(y0, u0, lower, upper, aLower, aUpper, uM, false)
}

// ProducerRisk returns the probability that a conforming item is rejected. Arguments and errors as ConsumerRisk.
func ProducerRisk[T Float](y0, u0, lower, upper, aLower, aUpper, uM T) (T, error) {
	return confRisk(y0, u0, lower, upper, aLower, aUpper, uM, true)
}
