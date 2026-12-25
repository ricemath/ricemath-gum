//! Conformity decisions and laboratory comparison scores for the numbered call interface.
//! Function numbers 43 to 63. A tolerance limit that is NaN is absent: `-inf` for the lower limit
//! and `+inf` for the upper limit, as in the C library. No formula is written here: each function
//! calls the core.
use crate::{Args, Fault};
use ricemath_gum::comparison::{self, ScoreClass, ScoreKind};
use ricemath_gum::conformity::{self, Decision, DecisionRule};
use ricemath_gum::{Error, Float};
use ricemath_gum_capi::fault_of;

/// The first function number of this module.
pub(crate) const FIRST: u32 = 43;
/// The number of functions of this module.
pub(crate) const COUNT: u32 = 21;

fn lo<T: Float>(x: T) -> T {
    if x.is_nan() { -T::INFINITY } else { x }
}
fn hi<T: Float>(x: T) -> T {
    if x.is_nan() { T::INFINITY } else { x }
}

fn fail(e: &Error, names: &[&str]) -> Fault {
    Fault::Core(fault_of(e, names))
}

fn put<T: Float, const K: usize>(
    out: &mut Vec<f64>,
    r: Result<[T; K], Error>,
    names: &[&str],
) -> Result<(), Fault> {
    let v = r.map_err(|e| fail(&e, names))?;
    out.extend(v.iter().map(|x| x.to_f64()));
    Ok(())
}

fn floats<T: Float, const N: usize>(a: &mut Args<'_>) -> Result<[T; N], Fault> {
    let mut v = [T::ZERO; N];
    for slot in &mut v {
        *slot = a.float::<T>()?;
    }
    Ok(v)
}

fn two_lists<T: Float>(
    a: &mut Args<'_>,
    names: &[&str],
    out: &mut Vec<f64>,
    f: u32,
) -> Result<(), Fault> {
    let (v, u) = (a.counted::<T>()?, a.rest::<T>());
    match f {
        61 => {
            let r = comparison::consistency_chi_square(&v, &u).and_then(|(q, dof, p)| {
                let d = u32::try_from(dof).map_err(|_| Error::InvalidInput {
                    name: "values",
                    reason: "has too many values",
                })?;
                Ok([q, T::from_u32(d), p])
            });
            put(out, r, names)
        }
        62 => {
            let r = comparison::consensus_dersimonian_laird(&v, &u).map(|(m, s, t)| [m, s, t]);
            put(out, r, names)
        }
        _ => {
            let r = comparison::consensus_mandel_paule(&v, &u).map(|(m, s, t)| [m, s, t]);
            put(out, r, names)
        }
    }
}

/// Runs function `f` (43 to 63) with the arguments `a`.
pub(crate) fn run<T: Float>(f: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    if f <= 52 {
        run_conformity::<T>(f, a, out)
    } else {
        run_comparison::<T>(f, a, out)
    }
}

fn run_conformity<T: Float>(f: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    macro_rules! one {
        ($pat:pat => $core:expr, $n:literal, [$($name:literal),+]) => {{
            let v = floats::<T, $n>(a)?;
            a.end()?;
            let names: &[&str] = &[$($name),+];
            let $pat = v;
            let r = $core.map(|x| [x]);
            put(out, r, names)
        }};
    }
    macro_rules! pair {
        ($pat:pat => $core:expr, $n:literal, [$($name:literal),+]) => {{
            let v = floats::<T, $n>(a)?;
            a.end()?;
            let names: &[&str] = &[$($name),+];
            let $pat = v;
            let r = $core.map(|(x, y)| [x, y]);
            put(out, r, names)
        }};
    }
    match f {
        43 => {
            one!([y, u, nu, l, h] => conformity::conformity_probability(y, u, nu, lo(l), hi(h)), 5, ["y", "u", "nu", "lower", "upper"])
        }
        44 => {
            one!([y, u, nu, l, h] => conformity::nonconformance_probability(y, u, nu, lo(l), hi(h)), 5, ["y", "u", "nu", "lower", "upper"])
        }
        45 => {
            pair!([l, h, u, p] => conformity::acceptance_limits(lo(l), hi(h), u, p), 4, ["lower", "upper", "u", "min_probability"])
        }
        46 => {
            one!([u, k] => conformity::guard_band_simple(u, k), 2, ["expanded_uncertainty", "multiplier"])
        }
        47 => {
            pair!([l, h, w] => conformity::acceptance_limits_guarded(lo(l), hi(h), w), 3, ["lower", "upper", "w"])
        }
        48 => decision::<T>(a, out),
        49 => {
            one!([l, h, u] => conformity::measurement_capability_index(l, h, u), 3, ["lower", "upper", "u"])
        }
        50 => {
            one!([l, h, u] => conformity::test_uncertainty_ratio(l, h, u), 3, ["lower", "upper", "expanded_uncertainty"])
        }
        51 => {
            one!([y, u, l, h, al, ah, um] => conformity::consumer_risk(y, u, lo(l), hi(h), lo(al), hi(ah), um), 7, ["y0", "u0", "lower", "upper", "a_lower", "a_upper", "u_m"])
        }
        52 => {
            one!([y, u, l, h, al, ah, um] => conformity::producer_risk(y, u, lo(l), hi(h), lo(al), hi(ah), um), 7, ["y0", "u0", "lower", "upper", "a_lower", "a_upper", "u_m"])
        }
        _ => Err(Fault::BadCall("unknown function")),
    }
}

fn run_comparison<T: Float>(f: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    macro_rules! one {
        ($pat:pat => $core:expr, $n:literal, [$($name:literal),+]) => {{
            let v = floats::<T, $n>(a)?;
            a.end()?;
            let names: &[&str] = &[$($name),+];
            let $pat = v;
            let r = $core.map(|x| [x]);
            put(out, r, names)
        }};
    }
    macro_rules! triple {
        ($pat:pat => $core:expr, $n:literal, [$($name:literal),+]) => {{
            let v = floats::<T, $n>(a)?;
            a.end()?;
            let names: &[&str] = &[$($name),+];
            let $pat = v;
            let r = $core.map(|(d, u, e)| [d, u, e]);
            put(out, r, names)
        }};
    }
    match f {
        53 => {
            one!([x, ux, r, ur] => comparison::en_number(x, ux, r, ur), 4, ["x", "expanded_u_x", "x_ref", "expanded_u_ref"])
        }
        54 => {
            one!([x, ux, r, ur] => comparison::zeta_score(x, ux, r, ur), 4, ["x", "u_x", "x_ref", "u_ref"])
        }
        55 => one!([x, g, s] => comparison::z_score(x, g, s), 3, ["x", "assigned", "sigma_pt"]),
        56 => {
            one!([x, g, s, ug] => comparison::z_prime_score(x, g, s, ug), 4, ["x", "assigned", "sigma_pt", "u_assigned"])
        }
        57 => score_class::<T>(a, out),
        58 => {
            triple!([x, ux, r, ur, c] => comparison::degree_of_equivalence(x, ux, r, ur, c), 5, ["x", "u_x", "x_ref", "u_ref", "covariance"])
        }
        59 => {
            triple!([x, ux, r, ur] => comparison::pairwise_degree_of_equivalence(x, ux, r, ur), 4, ["x_i", "u_i", "x_j", "u_j"])
        }
        60 => {
            let names: &[&str] = &["values", "uncertainties", "i"];
            let (v, u) = (a.counted::<T>()?, a.counted::<T>()?);
            let i = a.int()?;
            a.end()?;
            let r = comparison::degree_of_equivalence_to_weighted_mean(&v, &u, i)
                .map(|(d, s, e)| [d, s, e]);
            put(out, r, names)
        }
        61..=63 => two_lists::<T>(a, &["values", "uncertainties"], out, f),
        _ => Err(Fault::BadCall("unknown function")),
    }
}

fn decision<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let names: &[&str] = &["y", "u", "lower", "upper", "rule", "parameter"];
    let [y, u, l, h] = floats::<T, 4>(a)?;
    let rule = a.small()?;
    let parameter = a.float::<T>()?;
    a.end()?;
    let rule = match rule {
        0 => DecisionRule::SimpleAcceptance,
        1 => DecisionRule::GuardBand(parameter),
        2 => DecisionRule::MinProbability(parameter),
        _ => {
            return Err(fail(
                &Error::InvalidInput {
                    name: "rule",
                    reason: "rule must be 0, 1 or 2",
                },
                names,
            ));
        }
    };
    let r = conformity::decision(y, u, lo(l), hi(h), rule).map_err(|e| fail(&e, names))?;
    out.push(if r.decision == Decision::Accept {
        0.0
    } else {
        1.0
    });
    out.push(r.probability.to_f64());
    Ok(())
}

fn score_class<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let names: &[&str] = &["score", "kind"];
    let score = a.float::<T>()?;
    let kind = a.small()?;
    a.end()?;
    let kind = match kind {
        0 => ScoreKind::En,
        1 => ScoreKind::Zeta,
        2 => ScoreKind::Z,
        3 => ScoreKind::ZPrime,
        _ => {
            return Err(fail(
                &Error::InvalidInput {
                    name: "kind",
                    reason: "kind must be 0, 1, 2 or 3",
                },
                names,
            ));
        }
    };
    let c = comparison::score_class(score, kind).map_err(|e| fail(&e, names))?;
    out.push(match c {
        ScoreClass::Satisfactory => 0.0,
        ScoreClass::Questionable => 1.0,
        _ => 2.0,
    });
    Ok(())
}
