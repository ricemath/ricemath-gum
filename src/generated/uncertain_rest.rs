// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Forms with uncertainty that are written from the plain functions by a tool.
use crate::Error;
use crate::numeric_slope::std_devs;
use num_core::measured::Measured;
use num_core::measured::Uncertain;

/// [`en_number`](crate::comparison::en_number) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::en_number_u(m(10.3, 0.01), m(0.2, 0.001), m(10.0, 0.01), m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn en_number_u(
    x: Measured<f64>,
    expanded_u_x: Measured<f64>,
    x_ref: Measured<f64>,
    expanded_u_ref: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::comparison::en_number::<f64>(
        x.value(),
        expanded_u_x.value(),
        x_ref.value(),
        expanded_u_ref.value(),
    )?;
    let (spread, warning) = std_devs(
        |[x, expanded_u_x, x_ref, expanded_u_ref]: &[f64; 4]| {
            crate::comparison::en_number::<f64>(*x, *expanded_u_x, *x_ref, *expanded_u_ref)
                .ok()
                .map(|r| [r])
        },
        &["x", "expanded_u_x", "x_ref", "expanded_u_ref"],
        &[
            x.value(),
            expanded_u_x.value(),
            x_ref.value(),
            expanded_u_ref.value(),
        ],
        &[
            x.std_dev(),
            expanded_u_x.std_dev(),
            x_ref.std_dev(),
            expanded_u_ref.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`zeta_score`](crate::comparison::zeta_score) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::zeta_score_u(m(10.3, 0.01), m(0.1, 0.0005), m(10.0, 0.01), m(0.1, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn zeta_score_u(
    x: Measured<f64>,
    u_x: Measured<f64>,
    x_ref: Measured<f64>,
    u_ref: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::comparison::zeta_score::<f64>(x.value(), u_x.value(), x_ref.value(), u_ref.value())?;
    let (spread, warning) = std_devs(
        |[x, u_x, x_ref, u_ref]: &[f64; 4]| {
            crate::comparison::zeta_score::<f64>(*x, *u_x, *x_ref, *u_ref)
                .ok()
                .map(|r| [r])
        },
        &["x", "u_x", "x_ref", "u_ref"],
        &[x.value(), u_x.value(), x_ref.value(), u_ref.value()],
        &[x.std_dev(), u_x.std_dev(), x_ref.std_dev(), u_ref.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`z_score`](crate::comparison::z_score) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::z_score_u(m(12.0, 0.01), m(10.0, 0.01), m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn z_score_u(
    x: Measured<f64>,
    assigned: Measured<f64>,
    sigma_pt: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::comparison::z_score::<f64>(x.value(), assigned.value(), sigma_pt.value())?;
    let (spread, warning) = std_devs(
        |[x, assigned, sigma_pt]: &[f64; 3]| {
            crate::comparison::z_score::<f64>(*x, *assigned, *sigma_pt)
                .ok()
                .map(|r| [r])
        },
        &["x", "assigned", "sigma_pt"],
        &[x.value(), assigned.value(), sigma_pt.value()],
        &[x.std_dev(), assigned.std_dev(), sigma_pt.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`z_prime_score`](crate::comparison::z_prime_score) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::z_prime_score_u(m(12.0, 0.01), m(10.0, 0.01), m(0.3, 0.001), m(0.4, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn z_prime_score_u(
    x: Measured<f64>,
    assigned: Measured<f64>,
    sigma_pt: Measured<f64>,
    u_assigned: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::comparison::z_prime_score::<f64>(
        x.value(),
        assigned.value(),
        sigma_pt.value(),
        u_assigned.value(),
    )?;
    let (spread, warning) = std_devs(
        |[x, assigned, sigma_pt, u_assigned]: &[f64; 4]| {
            crate::comparison::z_prime_score::<f64>(*x, *assigned, *sigma_pt, *u_assigned)
                .ok()
                .map(|r| [r])
        },
        &["x", "assigned", "sigma_pt", "u_assigned"],
        &[
            x.value(),
            assigned.value(),
            sigma_pt.value(),
            u_assigned.value(),
        ],
        &[
            x.std_dev(),
            assigned.std_dev(),
            sigma_pt.std_dev(),
            u_assigned.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`degree_of_equivalence`](crate::comparison::degree_of_equivalence) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::degree_of_equivalence_u(m(10.3, 0.01), m(0.3, 0.001), m(10.0, 0.01), m(0.4, 0.002), m(0.01, 0.0005)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn degree_of_equivalence_u(
    x: Measured<f64>,
    u_x: Measured<f64>,
    x_ref: Measured<f64>,
    u_ref: Measured<f64>,
    covariance: Measured<f64>,
) -> Result<[Uncertain<f64>; 3], Error> {
    let plain_result = {
        let r = crate::comparison::degree_of_equivalence::<f64>(
            x.value(),
            u_x.value(),
            x_ref.value(),
            u_ref.value(),
            covariance.value(),
        )?;
        [r.0, r.1, r.2]
    };
    let (spread, warning) = std_devs(
        |[x, u_x, x_ref, u_ref, covariance]: &[f64; 5]| {
            crate::comparison::degree_of_equivalence::<f64>(*x, *u_x, *x_ref, *u_ref, *covariance)
                .ok()
                .map(|r| [r.0, r.1, r.2])
        },
        &["x", "u_x", "x_ref", "u_ref", "covariance"],
        &[
            x.value(),
            u_x.value(),
            x_ref.value(),
            u_ref.value(),
            covariance.value(),
        ],
        &[
            x.std_dev(),
            u_x.std_dev(),
            x_ref.std_dev(),
            u_ref.std_dev(),
            covariance.std_dev(),
        ],
    )?;
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning,
    }; 3];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = d;
    }
    Ok(out)
}

/// [`pairwise_degree_of_equivalence`](crate::comparison::pairwise_degree_of_equivalence) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::pairwise_degree_of_equivalence_u(m(10.3, 0.01), m(0.3, 0.001), m(10.0, 0.01), m(0.4, 0.002)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn pairwise_degree_of_equivalence_u(
    x_i: Measured<f64>,
    u_i: Measured<f64>,
    x_j: Measured<f64>,
    u_j: Measured<f64>,
) -> Result<[Uncertain<f64>; 3], Error> {
    let plain_result = {
        let r = crate::comparison::pairwise_degree_of_equivalence::<f64>(
            x_i.value(),
            u_i.value(),
            x_j.value(),
            u_j.value(),
        )?;
        [r.0, r.1, r.2]
    };
    let (spread, warning) = std_devs(
        |[x_i, u_i, x_j, u_j]: &[f64; 4]| {
            crate::comparison::pairwise_degree_of_equivalence::<f64>(*x_i, *u_i, *x_j, *u_j)
                .ok()
                .map(|r| [r.0, r.1, r.2])
        },
        &["x_i", "u_i", "x_j", "u_j"],
        &[x_i.value(), u_i.value(), x_j.value(), u_j.value()],
        &[x_i.std_dev(), u_i.std_dev(), x_j.std_dev(), u_j.std_dev()],
    )?;
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning,
    }; 3];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = d;
    }
    Ok(out)
}

/// [`conformity_probability`](crate::conformity::conformity_probability) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::conformity_probability_u(m(10.5, 0.02), m(0.5, 0.002), m(20.0, 0.05), m(9.0, 0.01), m(12.0, 0.01)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn conformity_probability_u(
    y: Measured<f64>,
    u: Measured<f64>,
    nu: Measured<f64>,
    lower: Measured<f64>,
    upper: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::conformity_probability::<f64>(
        y.value(),
        u.value(),
        nu.value(),
        lower.value(),
        upper.value(),
    )?;
    let (spread, warning) = std_devs(
        |[y, u, nu, lower, upper]: &[f64; 5]| {
            crate::conformity::conformity_probability::<f64>(*y, *u, *nu, *lower, *upper)
                .ok()
                .map(|r| [r])
        },
        &["y", "u", "nu", "lower", "upper"],
        &[
            y.value(),
            u.value(),
            nu.value(),
            lower.value(),
            upper.value(),
        ],
        &[
            y.std_dev(),
            u.std_dev(),
            nu.std_dev(),
            lower.std_dev(),
            upper.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`nonconformance_probability`](crate::conformity::nonconformance_probability) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::nonconformance_probability_u(m(10.5, 0.02), m(0.5, 0.002), m(20.0, 0.05), m(9.0, 0.01), m(12.0, 0.01)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn nonconformance_probability_u(
    y: Measured<f64>,
    u: Measured<f64>,
    nu: Measured<f64>,
    lower: Measured<f64>,
    upper: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::nonconformance_probability::<f64>(
        y.value(),
        u.value(),
        nu.value(),
        lower.value(),
        upper.value(),
    )?;
    let (spread, warning) = std_devs(
        |[y, u, nu, lower, upper]: &[f64; 5]| {
            crate::conformity::nonconformance_probability::<f64>(*y, *u, *nu, *lower, *upper)
                .ok()
                .map(|r| [r])
        },
        &["y", "u", "nu", "lower", "upper"],
        &[
            y.value(),
            u.value(),
            nu.value(),
            lower.value(),
            upper.value(),
        ],
        &[
            y.std_dev(),
            u.std_dev(),
            nu.std_dev(),
            lower.std_dev(),
            upper.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`acceptance_limits`](crate::conformity::acceptance_limits) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::acceptance_limits_u(m(9.0, 0.01), m(12.0, 0.01), m(0.5, 0.002), m(0.95, 0.0005)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn acceptance_limits_u(
    lower: Measured<f64>,
    upper: Measured<f64>,
    u: Measured<f64>,
    min_probability: Measured<f64>,
) -> Result<[Uncertain<f64>; 2], Error> {
    let plain_result = {
        let r = crate::conformity::acceptance_limits::<f64>(
            lower.value(),
            upper.value(),
            u.value(),
            min_probability.value(),
        )?;
        [r.0, r.1]
    };
    let (spread, warning) = std_devs(
        |[lower, upper, u, min_probability]: &[f64; 4]| {
            crate::conformity::acceptance_limits::<f64>(*lower, *upper, *u, *min_probability)
                .ok()
                .map(|r| [r.0, r.1])
        },
        &["lower", "upper", "u", "min_probability"],
        &[
            lower.value(),
            upper.value(),
            u.value(),
            min_probability.value(),
        ],
        &[
            lower.std_dev(),
            upper.std_dev(),
            u.std_dev(),
            min_probability.std_dev(),
        ],
    )?;
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = d;
    }
    Ok(out)
}

/// [`guard_band_simple`](crate::conformity::guard_band_simple) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::guard_band_simple_u(m(1.0, 0.005), m(0.8, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn guard_band_simple_u(
    expanded_uncertainty: Measured<f64>,
    multiplier: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::guard_band_simple::<f64>(
        expanded_uncertainty.value(),
        multiplier.value(),
    )?;
    let (spread, warning) = std_devs(
        |[expanded_uncertainty, multiplier]: &[f64; 2]| {
            crate::conformity::guard_band_simple::<f64>(*expanded_uncertainty, *multiplier)
                .ok()
                .map(|r| [r])
        },
        &["expanded_uncertainty", "multiplier"],
        &[expanded_uncertainty.value(), multiplier.value()],
        &[expanded_uncertainty.std_dev(), multiplier.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`acceptance_limits_guarded`](crate::conformity::acceptance_limits_guarded) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::acceptance_limits_guarded_u(m(9.0, 0.01), m(12.0, 0.01), m(0.5, 0.002)).unwrap();
/// assert!(r[0].std_dev >= 0.0);
/// ```
pub fn acceptance_limits_guarded_u(
    lower: Measured<f64>,
    upper: Measured<f64>,
    w: Measured<f64>,
) -> Result<[Uncertain<f64>; 2], Error> {
    let plain_result = {
        let r = crate::conformity::acceptance_limits_guarded::<f64>(
            lower.value(),
            upper.value(),
            w.value(),
        )?;
        [r.0, r.1]
    };
    let (spread, warning) = std_devs(
        |[lower, upper, w]: &[f64; 3]| {
            crate::conformity::acceptance_limits_guarded::<f64>(*lower, *upper, *w)
                .ok()
                .map(|r| [r.0, r.1])
        },
        &["lower", "upper", "w"],
        &[lower.value(), upper.value(), w.value()],
        &[lower.std_dev(), upper.std_dev(), w.std_dev()],
    )?;
    let mut out = [Uncertain {
        value: 0.0,
        std_dev: 0.0,
        warning,
    }; 2];
    for ((o, v), d) in out.iter_mut().zip(plain_result).zip(spread) {
        o.value = v;
        o.std_dev = d;
    }
    Ok(out)
}

/// [`measurement_capability_index`](crate::conformity::measurement_capability_index) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::measurement_capability_index_u(m(9.0, 0.01), m(12.0, 0.01), m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn measurement_capability_index_u(
    lower: Measured<f64>,
    upper: Measured<f64>,
    u: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::measurement_capability_index::<f64>(
        lower.value(),
        upper.value(),
        u.value(),
    )?;
    let (spread, warning) = std_devs(
        |[lower, upper, u]: &[f64; 3]| {
            crate::conformity::measurement_capability_index::<f64>(*lower, *upper, *u)
                .ok()
                .map(|r| [r])
        },
        &["lower", "upper", "u"],
        &[lower.value(), upper.value(), u.value()],
        &[lower.std_dev(), upper.std_dev(), u.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`test_uncertainty_ratio`](crate::conformity::test_uncertainty_ratio) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::test_uncertainty_ratio_u(m(9.0, 0.01), m(12.0, 0.01), m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn test_uncertainty_ratio_u(
    lower: Measured<f64>,
    upper: Measured<f64>,
    expanded_uncertainty: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::test_uncertainty_ratio::<f64>(
        lower.value(),
        upper.value(),
        expanded_uncertainty.value(),
    )?;
    let (spread, warning) = std_devs(
        |[lower, upper, expanded_uncertainty]: &[f64; 3]| {
            crate::conformity::test_uncertainty_ratio::<f64>(*lower, *upper, *expanded_uncertainty)
                .ok()
                .map(|r| [r])
        },
        &["lower", "upper", "expanded_uncertainty"],
        &[lower.value(), upper.value(), expanded_uncertainty.value()],
        &[
            lower.std_dev(),
            upper.std_dev(),
            expanded_uncertainty.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`consumer_risk`](crate::conformity::consumer_risk) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::consumer_risk_u(m(10.5, 0.02), m(0.5, 0.002), m(9.0, 0.01), m(12.0, 0.01), m(9.5, 0.01), m(11.5, 0.01), m(0.3, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn consumer_risk_u(
    y0: Measured<f64>,
    u0: Measured<f64>,
    lower: Measured<f64>,
    upper: Measured<f64>,
    a_lower: Measured<f64>,
    a_upper: Measured<f64>,
    u_m: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::consumer_risk::<f64>(
        y0.value(),
        u0.value(),
        lower.value(),
        upper.value(),
        a_lower.value(),
        a_upper.value(),
        u_m.value(),
    )?;
    let (spread, warning) = std_devs(
        |[y0, u0, lower, upper, a_lower, a_upper, u_m]: &[f64; 7]| {
            crate::conformity::consumer_risk::<f64>(
                *y0, *u0, *lower, *upper, *a_lower, *a_upper, *u_m,
            )
            .ok()
            .map(|r| [r])
        },
        &["y0", "u0", "lower", "upper", "a_lower", "a_upper", "u_m"],
        &[
            y0.value(),
            u0.value(),
            lower.value(),
            upper.value(),
            a_lower.value(),
            a_upper.value(),
            u_m.value(),
        ],
        &[
            y0.std_dev(),
            u0.std_dev(),
            lower.std_dev(),
            upper.std_dev(),
            a_lower.std_dev(),
            a_upper.std_dev(),
            u_m.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`producer_risk`](crate::conformity::producer_risk) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::producer_risk_u(m(10.5, 0.02), m(0.5, 0.002), m(9.0, 0.01), m(12.0, 0.01), m(9.5, 0.01), m(11.5, 0.01), m(0.3, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn producer_risk_u(
    y0: Measured<f64>,
    u0: Measured<f64>,
    lower: Measured<f64>,
    upper: Measured<f64>,
    a_lower: Measured<f64>,
    a_upper: Measured<f64>,
    u_m: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::conformity::producer_risk::<f64>(
        y0.value(),
        u0.value(),
        lower.value(),
        upper.value(),
        a_lower.value(),
        a_upper.value(),
        u_m.value(),
    )?;
    let (spread, warning) = std_devs(
        |[y0, u0, lower, upper, a_lower, a_upper, u_m]: &[f64; 7]| {
            crate::conformity::producer_risk::<f64>(
                *y0, *u0, *lower, *upper, *a_lower, *a_upper, *u_m,
            )
            .ok()
            .map(|r| [r])
        },
        &["y0", "u0", "lower", "upper", "a_lower", "a_upper", "u_m"],
        &[
            y0.value(),
            u0.value(),
            lower.value(),
            upper.value(),
            a_lower.value(),
            a_upper.value(),
            u_m.value(),
        ],
        &[
            y0.std_dev(),
            u0.std_dev(),
            lower.std_dev(),
            upper.std_dev(),
            a_lower.std_dev(),
            a_upper.std_dev(),
            u_m.std_dev(),
        ],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_factor_trapezoidal`](crate::coverage::coverage_factor_trapezoidal) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_factor_trapezoidal_u(m(0.95, 0.0005), m(0.6, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_factor_trapezoidal_u(
    p: Measured<f64>,
    beta: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::coverage::coverage_factor_trapezoidal::<f64>(p.value(), beta.value())?;
    let (spread, warning) = std_devs(
        |[p, beta]: &[f64; 2]| {
            crate::coverage::coverage_factor_trapezoidal::<f64>(*p, *beta)
                .ok()
                .map(|r| [r])
        },
        &["p", "beta"],
        &[p.value(), beta.value()],
        &[p.std_dev(), beta.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_probability_trapezoidal`](crate::coverage::coverage_probability_trapezoidal) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_probability_trapezoidal_u(m(1.5, 0.005), m(0.6, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_probability_trapezoidal_u(
    k: Measured<f64>,
    beta: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::coverage::coverage_probability_trapezoidal::<f64>(k.value(), beta.value())?;
    let (spread, warning) = std_devs(
        |[k, beta]: &[f64; 2]| {
            crate::coverage::coverage_probability_trapezoidal::<f64>(*k, *beta)
                .ok()
                .map(|r| [r])
        },
        &["k", "beta"],
        &[k.value(), beta.value()],
        &[k.std_dev(), beta.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_factor_arcsine`](crate::coverage::coverage_factor_arcsine) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_factor_arcsine_u(m(0.95, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_factor_arcsine_u(p: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::coverage::coverage_factor_arcsine::<f64>(p.value())?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| {
            crate::coverage::coverage_factor_arcsine::<f64>(*p)
                .ok()
                .map(|r| [r])
        },
        &["p"],
        &[p.value()],
        &[p.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_factor`](crate::coverage::coverage_factor) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_factor_u(m(0.95, 0.0005), m(10.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_factor_u(p: Measured<f64>, nu: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::coverage::coverage_factor::<f64>(p.value(), nu.value())?;
    let (spread, warning) = std_devs(
        |[p, nu]: &[f64; 2]| {
            crate::coverage::coverage_factor::<f64>(*p, *nu)
                .ok()
                .map(|r| [r])
        },
        &["p", "nu"],
        &[p.value(), nu.value()],
        &[p.std_dev(), nu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`expanded_uncertainty`](crate::coverage::expanded_uncertainty) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::expanded_uncertainty_u(m(1.0, 0.005), m(0.95, 0.0005), m(10.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn expanded_uncertainty_u(
    u_c: Measured<f64>,
    p: Measured<f64>,
    nu: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::coverage::expanded_uncertainty::<f64>(u_c.value(), p.value(), nu.value())?;
    let (spread, warning) = std_devs(
        |[u_c, p, nu]: &[f64; 3]| {
            crate::coverage::expanded_uncertainty::<f64>(*u_c, *p, *nu)
                .ok()
                .map(|r| [r])
        },
        &["u_c", "p", "nu"],
        &[u_c.value(), p.value(), nu.value()],
        &[u_c.std_dev(), p.std_dev(), nu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_probability`](crate::coverage::coverage_probability) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_probability_u(m(2.0, 0.01), m(10.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_probability_u(
    k: Measured<f64>,
    nu: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::coverage::coverage_probability::<f64>(k.value(), nu.value())?;
    let (spread, warning) = std_devs(
        |[k, nu]: &[f64; 2]| {
            crate::coverage::coverage_probability::<f64>(*k, *nu)
                .ok()
                .map(|r| [r])
        },
        &["k", "nu"],
        &[k.value(), nu.value()],
        &[k.std_dev(), nu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_region_probability`](crate::coverage::coverage_region_probability) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_region_probability_u(m(2.0, 0.01), 2).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_region_probability_u(k: Measured<f64>, m: u32) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::coverage::coverage_region_probability::<f64>(k.value(), m)?;
    let (spread, warning) = std_devs(
        |[k]: &[f64; 1]| {
            crate::coverage::coverage_region_probability::<f64>(*k, m)
                .ok()
                .map(|r| [r])
        },
        &["k"],
        &[k.value()],
        &[k.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`coverage_region_factor`](crate::coverage::coverage_region_factor) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::coverage_region_factor_u(m(0.95, 0.0005), 2).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn coverage_region_factor_u(p: Measured<f64>, m: u32) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::coverage::coverage_region_factor::<f64>(p.value(), m)?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| {
            crate::coverage::coverage_region_factor::<f64>(*p, m)
                .ok()
                .map(|r| [r])
        },
        &["p"],
        &[p.value()],
        &[p.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`normal_cdf`](crate::normal::normal_cdf) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::normal_cdf_u(m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn normal_cdf_u(z: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::normal::normal_cdf::<f64>(z.value())?;
    let (spread, warning) = std_devs(
        |[z]: &[f64; 1]| crate::normal::normal_cdf::<f64>(*z).ok().map(|r| [r]),
        &["z"],
        &[z.value()],
        &[z.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`normal_quantile`](crate::normal::normal_quantile) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::normal_quantile_u(m(0.9, 0.0005)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn normal_quantile_u(p: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::normal::normal_quantile::<f64>(p.value())?;
    let (spread, warning) = std_devs(
        |[p]: &[f64; 1]| crate::normal::normal_quantile::<f64>(*p).ok().map(|r| [r]),
        &["p"],
        &[p.value()],
        &[p.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`student_t_cdf`](crate::student_t::student_t_cdf) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::student_t_cdf_u(m(1.5, 0.005), m(10.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn student_t_cdf_u(t: Measured<f64>, nu: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::student_t::student_t_cdf::<f64>(t.value(), nu.value())?;
    let (spread, warning) = std_devs(
        |[t, nu]: &[f64; 2]| {
            crate::student_t::student_t_cdf::<f64>(*t, *nu)
                .ok()
                .map(|r| [r])
        },
        &["t", "nu"],
        &[t.value(), nu.value()],
        &[t.std_dev(), nu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`student_t_quantile`](crate::student_t::student_t_quantile) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::student_t_quantile_u(m(0.9, 0.0005), m(10.0, 0.05)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn student_t_quantile_u(p: Measured<f64>, nu: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::student_t::student_t_quantile::<f64>(p.value(), nu.value())?;
    let (spread, warning) = std_devs(
        |[p, nu]: &[f64; 2]| {
            crate::student_t::student_t_quantile::<f64>(*p, *nu)
                .ok()
                .map(|r| [r])
        },
        &["p", "nu"],
        &[p.value(), nu.value()],
        &[p.std_dev(), nu.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`type_b_degrees_of_freedom`](crate::welch::type_b_degrees_of_freedom) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::type_b_degrees_of_freedom_u(m(0.25, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn type_b_degrees_of_freedom_u(
    relative_uncertainty: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::welch::type_b_degrees_of_freedom::<f64>(relative_uncertainty.value())?;
    let (spread, warning) = std_devs(
        |[relative_uncertainty]: &[f64; 1]| {
            crate::welch::type_b_degrees_of_freedom::<f64>(*relative_uncertainty)
                .ok()
                .map(|r| [r])
        },
        &["relative_uncertainty"],
        &[relative_uncertainty.value()],
        &[relative_uncertainty.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`type_b_rectangular`](crate::welch::type_b_rectangular) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::type_b_rectangular_u(m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn type_b_rectangular_u(half_width: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::welch::type_b_rectangular::<f64>(half_width.value())?;
    let (spread, warning) = std_devs(
        |[half_width]: &[f64; 1]| {
            crate::welch::type_b_rectangular::<f64>(*half_width)
                .ok()
                .map(|r| [r])
        },
        &["half_width"],
        &[half_width.value()],
        &[half_width.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`type_b_triangular`](crate::welch::type_b_triangular) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::type_b_triangular_u(m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn type_b_triangular_u(half_width: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::welch::type_b_triangular::<f64>(half_width.value())?;
    let (spread, warning) = std_devs(
        |[half_width]: &[f64; 1]| {
            crate::welch::type_b_triangular::<f64>(*half_width)
                .ok()
                .map(|r| [r])
        },
        &["half_width"],
        &[half_width.value()],
        &[half_width.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`type_b_arcsine`](crate::welch::type_b_arcsine) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::type_b_arcsine_u(m(0.5, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn type_b_arcsine_u(half_width: Measured<f64>) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::welch::type_b_arcsine::<f64>(half_width.value())?;
    let (spread, warning) = std_devs(
        |[half_width]: &[f64; 1]| {
            crate::welch::type_b_arcsine::<f64>(*half_width)
                .ok()
                .map(|r| [r])
        },
        &["half_width"],
        &[half_width.value()],
        &[half_width.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`type_b_trapezoidal`](crate::welch::type_b_trapezoidal) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::type_b_trapezoidal_u(m(0.5, 0.002), m(0.6, 0.002)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn type_b_trapezoidal_u(
    half_width: Measured<f64>,
    beta: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result = crate::welch::type_b_trapezoidal::<f64>(half_width.value(), beta.value())?;
    let (spread, warning) = std_devs(
        |[half_width, beta]: &[f64; 2]| {
            crate::welch::type_b_trapezoidal::<f64>(*half_width, *beta)
                .ok()
                .map(|r| [r])
        },
        &["half_width", "beta"],
        &[half_width.value(), beta.value()],
        &[half_width.std_dev(), beta.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}

/// [`type_b_curvilinear_trapezoidal`](crate::welch::type_b_curvilinear_trapezoidal) for measured inputs: the plain result with its standard deviation.
///
/// First-order rule for independent inputs; the slopes are central differences that are
/// checked from both sides.
/// The value is the plain result, bit for bit. Units and valid range: see the plain function.
///
/// # Errors
/// Those of the plain function; no value where a slope is not finite or is different on the
/// two sides.
///
/// # Usage
/// ```
/// use num_core::measured::Measured;
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = ricemath_gum::uncertain_rest::type_b_curvilinear_trapezoidal_u(m(0.5, 0.002), m(0.2, 0.001)).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
pub fn type_b_curvilinear_trapezoidal_u(
    half_width: Measured<f64>,
    d: Measured<f64>,
) -> Result<Uncertain<f64>, Error> {
    let plain_result =
        crate::welch::type_b_curvilinear_trapezoidal::<f64>(half_width.value(), d.value())?;
    let (spread, warning) = std_devs(
        |[half_width, d]: &[f64; 2]| {
            crate::welch::type_b_curvilinear_trapezoidal::<f64>(*half_width, *d)
                .ok()
                .map(|r| [r])
        },
        &["half_width", "d"],
        &[half_width.value(), d.value()],
        &[half_width.std_dev(), d.std_dev()],
    )?;
    let [d] = spread;
    Ok(Uncertain {
        value: plain_result,
        std_dev: d,
        warning,
    })
}
