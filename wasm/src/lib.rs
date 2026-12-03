//! WebAssembly module of ricemath-gum with a plain C ABI and no import.
//! The host writes the argument list (f64 values), calls `rm_gum_wasm_call` or
//! `rm_gum_wasm_call_f32` with a function number, and reads the result list.
//! The safe function [`call`] has no formula of its own: it calls the core.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_gum::budget::{
    contribution_shares, relative_uncertainty_power_model, uncertainty_budget,
    uncertainty_contributions,
};
use ricemath_gum::combine::{
    combined_standard_uncertainty, combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_covariance, output_correlation, output_covariance,
};
use ricemath_gum::coverage::{
    coverage_factor, coverage_factor_arcsine, coverage_factor_trapezoidal, coverage_probability,
    coverage_probability_trapezoidal, coverage_region_factor, coverage_region_probability,
    expanded_uncertainty,
};
use ricemath_gum::monte_carlo::{
    monte_carlo_adaptive, monte_carlo_fixed, monte_carlo_fixed_correlated,
};
use ricemath_gum::normal::{normal_cdf, normal_quantile};
use ricemath_gum::student_t::{student_t_cdf, student_t_quantile};
use ricemath_gum::summary::{
    McSummary, gum_validation, mc_coverage_region_factor, mc_multivariate_summary, mc_summary,
    type_a_correlation, type_a_covariance_of_means, type_a_evaluation,
};
use ricemath_gum::welch::{
    effective_degrees_of_freedom, type_b_arcsine, type_b_curvilinear_trapezoidal,
    type_b_degrees_of_freedom, type_b_rectangular, type_b_trapezoidal, type_b_triangular,
};
use ricemath_gum::{
    Dual, Error, Float, Jet, Model, RandomSource, Scalar, mixed_derivatives, sample,
    second_order_standard_uncertainty, sensitivity_coefficients, uniform_open,
};
use ricemath_gum_capi::{RmGumDistribution, RmGumErrorDetail, distribution_of, fault_of};

/// Status of a call that the module rejects before the core runs.
pub const RM_GUM_WASM_BAD_CALL: i32 = 100;
/// Most values in one argument list or result list.
pub const MAX_VALUES: usize = 16_777_216;
/// Number of functions with a C export; their numbers come first, in the order of `capi/src/lib.rs`.
pub const C_EXPORT_COUNT: usize = 17;

/// Function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 43] = [
    c"normal_cdf",
    c"normal_quantile",
    c"student_t_cdf",
    c"student_t_quantile",
    c"coverage_factor",
    c"expanded_uncertainty",
    c"coverage_probability",
    c"type_b_degrees_of_freedom",
    c"combined_standard_uncertainty",
    c"combined_standard_uncertainty_correlated",
    c"combined_standard_uncertainty_covariance",
    c"effective_degrees_of_freedom",
    c"uniform_open",
    c"mc_summary",
    c"sample",
    c"monte_carlo_fixed",
    c"monte_carlo_adaptive",
    c"uncertainty_budget",
    c"sensitivity_coefficients",
    c"mixed_derivatives",
    c"second_order_standard_uncertainty",
    c"uncertainty_contributions",
    c"contribution_shares",
    c"relative_uncertainty_power_model",
    c"output_covariance",
    c"output_correlation",
    c"coverage_factor_trapezoidal",
    c"coverage_probability_trapezoidal",
    c"coverage_factor_arcsine",
    c"coverage_region_probability",
    c"coverage_region_factor",
    c"monte_carlo_fixed_correlated",
    c"type_a_evaluation",
    c"type_a_covariance_of_means",
    c"type_a_correlation",
    c"gum_validation",
    c"mc_multivariate_summary",
    c"mc_coverage_region_factor",
    c"type_b_rectangular",
    c"type_b_triangular",
    c"type_b_arcsine",
    c"type_b_trapezoidal",
    c"type_b_curvilinear_trapezoidal",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module rejected the call: wrong count, unknown number or too many values.
    BadCall(&'static str),
    /// The core returned an error; the C library code and detail.
    Core(ricemath_gum_capi::Fault),
}

type Handler = fn(&mut Args<'_>, &mut Vec<f64>) -> Result<(), Fault>;

struct Args<'a>(&'a [f64]);
impl Args<'_> {
    fn take(&mut self) -> Result<f64, Fault> {
        let (head, tail) = self
            .0
            .split_first()
            .ok_or(Fault::BadCall("too few arguments"))?;
        self.0 = tail;
        Ok(*head)
    }
    fn float<T: Float>(&mut self) -> Result<T, Fault> {
        self.take().map(T::from_f64)
    }
    // An integer argument is a nonnegative whole number up to `MAX_VALUES`; no cast is needed.
    fn int(&mut self) -> Result<usize, Fault> {
        let (mut rest, mut n) = (self.take()?, 0_usize);
        for bit in (0..=24_u32).rev() {
            if rest >= f64::from(1_u32 << bit) {
                rest -= f64::from(1_u32 << bit);
                n |= 1_usize << bit;
            }
        }
        if rest.to_bits() << 1 == 0 && n <= MAX_VALUES {
            Ok(n)
        } else {
            Err(Fault::BadCall(
                "an integer argument is not a whole number in range",
            ))
        }
    }
    fn small(&mut self) -> Result<u32, Fault> {
        u32::try_from(self.int()?).map_err(|_| Fault::BadCall("integer too large"))
    }
    fn bits(&mut self) -> Result<u64, Fault> {
        self.take().map(f64::to_bits)
    }
    fn rest<T: Float>(&mut self) -> Vec<T> {
        let all = core::mem::take(&mut self.0);
        all.iter().map(|&v| T::from_f64(v)).collect()
    }
    fn counted<T: Float>(&mut self) -> Result<Vec<T>, Fault> {
        let n = self.int()?;
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or(Fault::BadCall("too few arguments"))?;
        self.0 = tail;
        Ok(head.iter().map(|&v| T::from_f64(v)).collect())
    }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(Fault::BadCall("too many arguments"))
        }
    }
}

fn push<T: Float>(out: &mut Vec<f64>, r: Result<T, Error>, names: &[&str]) -> Result<(), Fault> {
    out.push(r.map_err(|e| Fault::Core(fault_of(&e, names)))?.to_f64());
    Ok(())
}
fn push_all<T: Float>(
    out: &mut Vec<f64>,
    r: Result<(), Error>,
    v: &[T],
    n: &[&str],
) -> Result<(), Fault> {
    r.map_err(|e| Fault::Core(fault_of(&e, n)))?;
    out.extend(v.iter().map(|x| x.to_f64()));
    Ok(())
}

macro_rules! floats {
    ($name:ident, $core:path, $($a:ident),+) => {
        fn $name<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
            $(let $a = a.float::<T>()?;)+
            a.end()?;
            push(out, $core($($a),+), &[$(stringify!($a)),+])
        }
    };
}
floats!(f_normal_cdf, normal_cdf, z);
floats!(f_normal_quantile, normal_quantile, p);
floats!(f_student_t_cdf, student_t_cdf, t, nu);
floats!(f_student_t_quantile, student_t_quantile, p, nu);
floats!(f_coverage_factor, coverage_factor, p, nu);
floats!(f_expanded_uncertainty, expanded_uncertainty, u_c, p, nu);
floats!(f_coverage_probability, coverage_probability, k, nu);
floats!(f_factor_trapezoidal, coverage_factor_trapezoidal, p, beta);
floats!(
    f_probability_trapezoidal,
    coverage_probability_trapezoidal,
    k,
    beta
);
floats!(f_factor_arcsine, coverage_factor_arcsine, p);

fn f_region_probability<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (k, m) = (a.float::<T>()?, a.small()?);
    a.end()?;
    push(out, coverage_region_probability(k, m), &["k", "m"])
}
fn f_region_factor<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (p, m) = (a.float::<T>()?, a.small()?);
    a.end()?;
    push(out, coverage_region_factor(p, m), &["p", "m"])
}
fn f_combined<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (c, u) = (a.counted::<T>()?, a.rest::<T>());
    push(out, combined_standard_uncertainty(&c, &u), &["c", "u"])
}
fn f_correlated<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (c, u, r) = (a.counted::<T>()?, a.counted::<T>()?, a.rest::<T>());
    push(
        out,
        combined_standard_uncertainty_correlated(&c, &u, &r),
        &["c", "u", "r"],
    )
}
fn f_covariance<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (c, v) = (a.counted::<T>()?, a.rest::<T>());
    push(
        out,
        combined_standard_uncertainty_covariance(&c, &v),
        &["c", "v"],
    )
}
fn square(m: usize) -> Result<usize, Fault> {
    m.checked_mul(m)
        .filter(|n| *n <= MAX_VALUES)
        .ok_or(Fault::BadCall("matrix too large"))
}
fn f_output_covariance<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = a.int()?;
    let (c, v, mut o) = (a.counted::<T>()?, a.rest::<T>(), vec![T::ZERO; square(m)?]);
    push_all(
        out,
        output_covariance(&c, m, &v, &mut o),
        &o,
        &["c", "m", "v", "out"],
    )
}
fn f_output_correlation<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = a.int()?;
    let (u_y, mut o) = (a.rest::<T>(), vec![T::ZERO; square(m)?]);
    push_all(
        out,
        output_correlation(&u_y, m, &mut o),
        &o,
        &["u_y", "m", "out"],
    )
}
fn f_uniform_open<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let bits = a.bits()?;
    a.end()?;
    out.push(uniform_open::<T>(bits).to_f64());
    Ok(())
}

// A random source for `sample`: SplitMix64 on the seed given in the argument list.
struct SplitMix(u64);
impl RandomSource for SplitMix {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
fn f_sample<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let kind = i32::try_from(a.int()?).map_err(|_| Fault::BadCall("kind too large"))?;
    let (x, y, z) = (a.float::<T>()?, a.float::<T>()?, a.float::<T>()?);
    let mut rng = SplitMix(a.bits()?);
    a.end()?;
    let names = ["kind", "a", "b", "c", "seed"];
    let d = distribution_of(&RmGumDistribution {
        a: x,
        b: y,
        c: z,
        kind,
    })
    .map_err(|e| Fault::Core(fault_of(&e, &names)))?;
    push(out, sample(&d, &mut rng), &names)
}

// The built-in models of the model functions: 0 sum, 1 product, 2 sum of squares of the inputs.
struct Builtin(u32);
impl<T: Float> Model<T> for Builtin {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        match self.0 {
            0 => x.iter().fold(S::constant(T::ZERO), |s, v| s + *v),
            1 => x.iter().fold(S::constant(T::ONE), |s, v| s * *v),
            _ => x.iter().fold(S::constant(T::ZERO), |s, v| s + *v * *v),
        }
    }
}
fn model(a: &mut Args<'_>) -> Result<Builtin, Fault> {
    Some(a.small()?)
        .filter(|m| *m < 3)
        .map(Builtin)
        .ok_or(Fault::BadCall("unknown model"))
}
fn f_sensitivity<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (m, x) = (model(a)?, a.rest::<T>());
    let (mut work, mut c) = (
        vec![Dual::constant(T::ZERO); x.len()],
        vec![T::ZERO; x.len()],
    );
    let value = sensitivity_coefficients(&m, &x, &mut work, &mut c)
        .map_err(|e| Fault::Core(fault_of(&e, &["model", "x", "work", "c"])))?;
    out.push(value.to_f64());
    out.extend(c.iter().map(|v| v.to_f64()));
    Ok(())
}
fn f_mixed<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (m, i, j, x) = (model(a)?, a.int()?, a.int()?, a.rest::<T>());
    let mut work = vec![Jet::constant(T::ZERO); x.len()];
    let d = mixed_derivatives(&m, &x, i, j, &mut work)
        .map_err(|e| Fault::Core(fault_of(&e, &["model", "x", "i", "j", "work"])))?;
    out.extend([d.value, d.d_i, d.d_j, d.d_ii, d.d_ij, d.d_jj].map(Float::to_f64));
    Ok(())
}
fn f_second_order<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (m, x, u) = (model(a)?, a.counted::<T>()?, a.rest::<T>());
    let mut work = vec![Jet::constant(T::ZERO); x.len()];
    push(
        out,
        second_order_standard_uncertainty(&m, &x, &u, &mut work),
        &["model", "x", "u", "work"],
    )
}

fn summary_values<T: Float>(s: McSummary<T>) -> [T; 6] {
    [
        s.mean,
        s.standard_uncertainty,
        s.symmetric_low,
        s.symmetric_high,
        s.shortest_low,
        s.shortest_high,
    ]
}
fn room(a: usize, b: usize) -> Result<usize, Fault> {
    a.checked_add(b)
        .filter(|n| *n <= MAX_VALUES)
        .ok_or(Fault::BadCall("buffer too large"))
}
floats!(f_type_b_df, type_b_degrees_of_freedom, relative_uncertainty);
floats!(f_rectangular, type_b_rectangular, half_width);
floats!(f_triangular, type_b_triangular, half_width);
floats!(f_arcsine, type_b_arcsine, half_width);
floats!(f_trapezoidal, type_b_trapezoidal, half_width, beta);
floats!(f_curvilinear, type_b_curvilinear_trapezoidal, half_width, d);
fn remaining<T: Float>(function: u32, a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let names: &[&str] = match function {
        11 => &["c", "u", "nu"],
        13 => &["values", "p"],
        15 => &["model", "inputs", "rng", "p", "x", "values"],
        16 => &[
            "model",
            "inputs",
            "rng",
            "p",
            "significant_digits",
            "x",
            "values",
        ],
        17 => &["model", "x", "u", "nu", "r", "p", "work", "c"],
        21 | 22 => &["c", "u", "out"],
        23 => &["p", "x", "u"],
        31 => &["model", "mean", "v", "rng", "p", "work", "values"],
        32 => &["values"],
        33 | 34 => &["x", "y"],
        35 => &[
            "y",
            "u_expanded",
            "low",
            "high",
            "u_mc",
            "significant_digits",
        ],
        36 => &["values", "m", "estimate", "covariance"],
        37 => &["values", "m", "estimate", "covariance", "p", "work"],
        _ => &[],
    };
    let fail = |e| Fault::Core(fault_of(&e, names));
    match function {
        7 => f_type_b_df::<T>(a, out),
        38 => f_rectangular::<T>(a, out),
        39 => f_triangular::<T>(a, out),
        40 => f_arcsine::<T>(a, out),
        41 => f_trapezoidal::<T>(a, out),
        42 => f_curvilinear::<T>(a, out),
        11 | 23 => {
            let (x, y, z) = (a.counted::<T>()?, a.counted::<T>()?, a.rest::<T>());
            push(
                out,
                if function == 11 {
                    effective_degrees_of_freedom(&x, &y, &z)
                } else {
                    relative_uncertainty_power_model(&x, &y, &z)
                },
                names,
            )
        }
        21 | 22 | 33 | 34 => {
            let (x, y) = (a.counted::<T>()?, a.rest::<T>());
            let mut o = vec![T::ZERO; x.len()];
            let r = match function {
                21 => uncertainty_contributions(&x, &y, &mut o),
                22 => contribution_shares(&x, &y, &mut o),
                33 => type_a_covariance_of_means(&x, &y),
                _ => type_a_correlation(&x, &y),
            };
            push(out, r, names)?;
            if function < 23 {
                out.extend(o.iter().map(|v| v.to_f64()));
            }
            Ok(())
        }
        32 => {
            let v = type_a_evaluation(&a.rest::<T>()).map_err(fail)?;
            out.extend(
                [
                    v.mean,
                    v.standard_deviation,
                    v.standard_uncertainty,
                    v.degrees_of_freedom,
                ]
                .map(Float::to_f64),
            );
            Ok(())
        }
        13 => {
            let (p, mut values) = (a.float::<T>()?, a.rest::<T>());
            out.extend(
                summary_values(mc_summary(&mut values, p).map_err(fail)?).map(Float::to_f64),
            );
            Ok(())
        }
        35 => {
            let (y, u, low, high, mc, digits) = (
                a.float::<T>()?,
                a.float::<T>()?,
                a.float::<T>()?,
                a.float::<T>()?,
                a.float::<T>()?,
                a.small()?,
            );
            a.end()?;
            let g = gum_validation(y, u, low, high, mc, digits).map_err(fail)?;
            out.extend(
                [
                    g.d_low,
                    g.d_high,
                    g.delta,
                    if g.passed { T::ONE } else { T::ZERO },
                ]
                .map(Float::to_f64),
            );
            Ok(())
        }
        36 | 37 => {
            let m = a.int()?;
            let mm = square(m)?;
            if function == 36 {
                let values = a.rest::<T>();
                let (mut e, mut c) = (vec![T::ZERO; m], vec![T::ZERO; mm]);
                room(m, mm)?;
                mc_multivariate_summary(&values, m, &mut e, &mut c).map_err(fail)?;
                out.extend(e.iter().chain(&c).map(|v| v.to_f64()));
                Ok(())
            } else {
                let (p, e, c, v) = (
                    a.float::<T>()?,
                    a.counted::<T>()?,
                    a.counted::<T>()?,
                    a.rest::<T>(),
                );
                let mut work = vec![T::ZERO; room(mm, v.len().checked_div(m).unwrap_or(0))?];
                push(
                    out,
                    mc_coverage_region_factor(&v, m, &e, &c, p, &mut work),
                    names,
                )
            }
        }
        17 => {
            let (m, p, x, u, nu, r) = (
                model(a)?,
                a.float::<T>()?,
                a.counted::<T>()?,
                a.counted::<T>()?,
                a.counted::<T>()?,
                a.rest::<T>(),
            );
            let (mut work, mut c) = (
                vec![Dual::constant(T::ZERO); x.len()],
                vec![T::ZERO; x.len()],
            );
            let b = uncertainty_budget(
                &m,
                &x,
                &u,
                &nu,
                if r.is_empty() { None } else { Some(&r) },
                p,
                &mut work,
                &mut c,
            )
            .map_err(fail)?;
            out.extend(
                [
                    b.y,
                    b.combined_standard_uncertainty,
                    b.effective_degrees_of_freedom,
                    b.coverage_factor,
                    b.expanded_uncertainty,
                ]
                .map(Float::to_f64),
            );
            out.extend(c.iter().map(|v| v.to_f64()));
            Ok(())
        }
        15 | 16 | 31 => {
            let (m, p, mut rng, count) =
                (model(a)?, a.float::<T>()?, SplitMix(a.bits()?), a.int()?);
            let mut values = vec![T::ZERO; count];
            if function == 31 {
                let (mean, v) = (a.counted::<T>()?, a.rest::<T>());
                let mut work =
                    vec![T::ZERO; room(square(mean.len())?, room(mean.len(), mean.len())?)?];
                out.extend(
                    summary_values(
                        monte_carlo_fixed_correlated(
                            &m,
                            &mean,
                            &v,
                            &mut rng,
                            p,
                            &mut work,
                            &mut values,
                        )
                        .map_err(fail)?,
                    )
                    .map(Float::to_f64),
                );
            } else {
                let digits = if function == 16 { a.small()? } else { 0 };
                let n = a.int()?;
                let mut inputs = Vec::new();
                for _ in 0..n {
                    let kind =
                        i32::try_from(a.int()?).map_err(|_| Fault::BadCall("kind too large"))?;
                    inputs.push(
                        distribution_of(&RmGumDistribution {
                            kind,
                            a: a.float::<T>()?,
                            b: a.float::<T>()?,
                            c: a.float::<T>()?,
                        })
                        .map_err(fail)?,
                    );
                }
                a.end()?;
                let mut x = vec![T::ZERO; n];
                if function == 15 {
                    out.extend(
                        summary_values(
                            monte_carlo_fixed(&m, &inputs, &mut rng, p, &mut x, &mut values)
                                .map_err(fail)?,
                        )
                        .map(Float::to_f64),
                    );
                } else {
                    let r =
                        monte_carlo_adaptive(&m, &inputs, &mut rng, p, digits, &mut x, &mut values)
                            .map_err(fail)?;
                    out.extend(summary_values(r.summary).map(Float::to_f64));
                    out.extend([
                        f64::from(
                            u32::try_from(r.trials)
                                .map_err(|_| Fault::BadCall("trials too large"))?,
                        ),
                        f64::from(
                            u32::try_from(r.batches)
                                .map_err(|_| Fault::BadCall("batches too large"))?,
                        ),
                        r.numerical_tolerance.to_f64(),
                    ]);
                }
            }
            Ok(())
        }
        _ => Err(Fault::BadCall("unknown function")),
    }
}

fn handler<T: Float>(function: u32) -> Option<Handler> {
    let table: [Option<Handler>; 43] = [
        Some(f_normal_cdf::<T>),
        Some(f_normal_quantile::<T>),
        Some(f_student_t_cdf::<T>),
        Some(f_student_t_quantile::<T>),
        Some(f_coverage_factor::<T>),
        Some(f_expanded_uncertainty::<T>),
        Some(f_coverage_probability::<T>),
        None,
        Some(f_combined::<T>),
        Some(f_correlated::<T>),
        Some(f_covariance::<T>),
        None,
        Some(f_uniform_open::<T>),
        None,
        Some(f_sample::<T>),
        None,
        None,
        None,
        Some(f_sensitivity::<T>),
        Some(f_mixed::<T>),
        Some(f_second_order::<T>),
        None,
        None,
        None,
        Some(f_output_covariance::<T>),
        Some(f_output_correlation::<T>),
        Some(f_factor_trapezoidal::<T>),
        Some(f_probability_trapezoidal::<T>),
        Some(f_factor_arcsine::<T>),
        Some(f_region_probability::<T>),
        Some(f_region_factor::<T>),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    ];
    table
        .get(usize::try_from(function).ok()?)
        .copied()
        .flatten()
}

/// Call a function by number with a list of f64 arguments; `T` is the float type of the core.
/// With `f32` each float argument is rounded to f32.
/// # Errors
/// `BadCall` for a wrong count, an unknown or not yet supported number or too many values;
/// `Core` for an error of the core. On error `out` is empty.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let h = handler::<T>(function).filter(|_| args.len() <= MAX_VALUES);
    let result = match h {
        Some(h) => h(&mut Args(args), out),
        None if args.len() <= MAX_VALUES => remaining::<T>(function, &mut Args(args), out),
        None => Err(Fault::BadCall("too many values")),
    };
    if result.is_err() {
        out.clear();
    }
    result
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmGumErrorDetail,
}
fn blank(code: i32) -> RmGumErrorDetail {
    RmGumErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: RmGumErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] } }) };
}
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let State {
            args,
            result,
            detail,
        } = &mut *s.borrow_mut();
        match call::<T>(function, args, result) {
            Ok(()) => *detail = blank(0),
            Err(Fault::Core(f)) => *detail = f.detail(),
            Err(Fault::BadCall(why)) => {
                *detail = blank(RM_GUM_WASM_BAD_CALL);
                for (slot, b) in detail.reason.iter_mut().zip(why.bytes().take(127)) {
                    *slot = c_char::from_ne_bytes([b]);
                }
            }
        }
        detail.code
    })
}

/// Set the length of the argument list (new values are zero); returns its address, or 0 if `count` is above the limit.
/// The address is valid until the next call of this function.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let args = &mut s.borrow_mut().args;
        match usize::try_from(count).ok().filter(|n| *n <= MAX_VALUES) {
            Some(n) => {
                args.resize(n, 0.0);
                address(args.as_ptr())
            }
            None => 0,
        }
    })
}
/// Call a function with f64 arithmetic. Status 0, a C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Call a function with f32 arithmetic: each float argument is rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_result_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().result.as_ptr()))
}
/// Length of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0))
}
/// Address of the detail record (`RmGumErrorDetail` of the C library) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_error_ptr() -> u32 {
    STATE.with(|s| address(&raw const s.borrow().detail))
}
/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of a function number, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|n| FUNCTION_NAMES.get(n))
        .map_or(0, |s| address(s.as_ptr()))
}
/// Address of the NUL-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_status_name(status: i32) -> u32 {
    if status == RM_GUM_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(ricemath_gum_capi::rm_gum_error_kind_name(status))
    }
}
/// Address of the NUL-terminated version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_version() -> u32 {
    address(ricemath_gum_capi::rm_gum_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn same<T: Float>(function: u32, args: &[f64], expected: &[T]) {
        let mut out = Vec::new();
        call::<T>(function, args, &mut out).unwrap();
        let want: Vec<f64> = expected.iter().map(|v| v.to_f64()).collect();
        assert_eq!(
            out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            want.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
            "function {function}"
        );
    }
    fn one<T: Float>(r: Result<T, Error>) -> [T; 1] {
        [r.unwrap()]
    }
    fn all<T: Float>() {
        let t = T::from_f64;
        let (c, u, r) = ([0.3, -1.1], [0.7, 0.2], [0.25]);
        let (tc, tu) = (c.map(t), u.map(t));
        same(0, &[0.3], &one(normal_cdf(t(0.3))));
        same(1, &[0.3], &one(normal_quantile(t(0.3))));
        same(2, &[0.7, 4.5], &one(student_t_cdf(t(0.7), t(4.5))));
        same(3, &[0.9, 4.5], &one(student_t_quantile(t(0.9), t(4.5))));
        same(4, &[0.95, 7.5], &one(coverage_factor(t(0.95), t(7.5))));
        same(
            5,
            &[0.8, 0.95, 7.5],
            &one(expanded_uncertainty(t(0.8), t(0.95), t(7.5))),
        );
        same(6, &[2.1, 7.5], &one(coverage_probability(t(2.1), t(7.5))));
        same(
            8,
            &[2.0, c[0], c[1], u[0], u[1]],
            &one(combined_standard_uncertainty(&tc, &tu)),
        );
        same(
            9,
            &[2.0, c[0], c[1], 2.0, u[0], u[1], 1.0, r[0], r[0], 1.0],
            &one(combined_standard_uncertainty_correlated(
                &tc,
                &tu,
                &[t(1.0), t(r[0]), t(r[0]), t(1.0)],
            )),
        );
        let v = [0.5, 0.1, 0.1, 0.4];
        same(
            10,
            &[2.0, c[0], c[1], v[0], v[1], v[2], v[3]],
            &one(combined_standard_uncertainty_covariance(&tc, &v.map(t))),
        );
        same(
            12,
            &[f64::from_bits(0x1234_5678_9ABC_DEF0)],
            &[uniform_open::<T>(0x1234_5678_9ABC_DEF0)],
        );
        let d = RmGumDistribution {
            a: t(1.0),
            b: t(2.0),
            c: t(0.0),
            kind: 0,
        };
        let want = sample(&distribution_of(&d).unwrap(), &mut SplitMix(7)).unwrap();
        same(14, &[0.0, 1.0, 2.0, 0.0, f64::from_bits(7)], &[want]);
        let mut o = [T::ZERO; 4];
        output_covariance(&[t(1.0), t(2.0), t(3.0), t(4.0)], 2, &v.map(t), &mut o).unwrap();
        same(
            24,
            &[2.0, 4.0, 1.0, 2.0, 3.0, 4.0, v[0], v[1], v[2], v[3]],
            &o,
        );
        output_correlation(&v.map(t), 2, &mut o).unwrap();
        same(25, &[2.0, v[0], v[1], v[2], v[3]], &o);
        same(
            26,
            &[0.95, 0.5],
            &one(coverage_factor_trapezoidal(t(0.95), t(0.5))),
        );
        same(
            27,
            &[1.9, 0.5],
            &one(coverage_probability_trapezoidal(t(1.9), t(0.5))),
        );
        same(28, &[0.95], &one(coverage_factor_arcsine(t(0.95))));
        same(
            29,
            &[1.9, 3.0],
            &one(coverage_region_probability(t(1.9), 3)),
        );
        same(30, &[0.95, 3.0], &one(coverage_region_factor(t(0.95), 3)));
    }
    fn model_calls<T: Float>() {
        let (x, u) = ([1.3, 2.1], [0.7, 0.2]);
        let (tx, tu) = (x.map(T::from_f64), u.map(T::from_f64));
        for id in 0..3 {
            let (mut work, mut cs) = ([Dual::constant(T::ZERO); 2], [T::ZERO; 2]);
            let value = sensitivity_coefficients(&Builtin(id), &tx, &mut work, &mut cs).unwrap();
            same(18, &[f64::from(id), x[0], x[1]], &[value, cs[0], cs[1]]);
            let mut jets = [Jet::constant(T::ZERO); 2];
            let d = mixed_derivatives(&Builtin(id), &tx, 0, 1, &mut jets).unwrap();
            same(
                19,
                &[f64::from(id), 0.0, 1.0, x[0], x[1]],
                &[d.value, d.d_i, d.d_j, d.d_ii, d.d_ij, d.d_jj],
            );
            let s = second_order_standard_uncertainty(&Builtin(id), &tx, &tu, &mut jets).unwrap();
            same(20, &[f64::from(id), 2.0, x[0], x[1], u[0], u[1]], &[s]);
        }
    }
    fn remaining_calls<T: Float>() {
        let t = T::from_f64;
        let (mut x, u, nu) = (
            [1.0, 2.0, 4.0].map(t),
            [0.2, 0.3, 0.4].map(t),
            [8.0, 9.0, 10.0].map(t),
        );
        same(7, &[0.2], &one(type_b_degrees_of_freedom(t(0.2))));
        same(
            11,
            &[3.0, 1.0, 2.0, 4.0, 3.0, 0.2, 0.3, 0.4, 8.0, 9.0, 10.0],
            &one(effective_degrees_of_freedom(&x, &u, &nu)),
        );
        let a = type_a_evaluation(&x).unwrap();
        same(
            32,
            &[1.0, 2.0, 4.0],
            &[
                a.mean,
                a.standard_deviation,
                a.standard_uncertainty,
                a.degrees_of_freedom,
            ],
        );
        for (id, result) in [
            (33, type_a_covariance_of_means(&x, &u)),
            (34, type_a_correlation(&x, &u)),
        ] {
            same(id, &[3.0, 1.0, 2.0, 4.0, 0.2, 0.3, 0.4], &one(result));
        }
        let summary = |s: McSummary<T>| {
            [
                s.mean,
                s.standard_uncertainty,
                s.symmetric_low,
                s.symmetric_high,
                s.shortest_low,
                s.shortest_high,
            ]
        };
        same(
            13,
            &[0.5, 1.0, 2.0, 4.0],
            &summary(mc_summary(&mut x, t(0.5)).unwrap()),
        );
        let g = gum_validation(t(2.0), t(1.0), t(1.0), t(3.0), t(0.5), 2).unwrap();
        same(
            35,
            &[2.0, 1.0, 1.0, 3.0, 0.5, 2.0],
            &[
                g.d_low,
                g.d_high,
                g.delta,
                if g.passed { T::ONE } else { T::ZERO },
            ],
        );
        let (mut e, mut c) = ([T::ZERO; 1], [T::ZERO; 1]);
        mc_multivariate_summary(&x, 1, &mut e, &mut c).unwrap();
        same(36, &[1.0, 1.0, 2.0, 4.0], &[e[0], c[0]]);
        let mut args = vec![1.0, 0.5, 1.0, e[0].to_f64(), 1.0, c[0].to_f64()];
        args.extend([1.0, 2.0, 4.0]);
        same(
            37,
            &args,
            &one(mc_coverage_region_factor(
                &x,
                1,
                &e,
                &c,
                t(0.5),
                &mut [T::ZERO; 4],
            )),
        );
        for (id, result) in [
            (38, type_b_rectangular(t(2.0))),
            (39, type_b_triangular(t(2.0))),
            (40, type_b_arcsine(t(2.0))),
        ] {
            same(id, &[2.0], &one(result));
        }
        same(41, &[2.0, 0.5], &one(type_b_trapezoidal(t(2.0), t(0.5))));
        same(
            42,
            &[2.0, 0.5],
            &one(type_b_curvilinear_trapezoidal(t(2.0), t(0.5))),
        );
        for id in [21, 22] {
            let mut out = [T::ZERO; 3];
            let value = if id == 21 {
                uncertainty_contributions(&x, &u, &mut out)
            } else {
                contribution_shares(&x, &u, &mut out)
            }
            .unwrap();
            same(
                id,
                &[3.0, 1.0, 2.0, 4.0, 0.2, 0.3, 0.4],
                &[value, out[0], out[1], out[2]],
            );
        }
        same(
            23,
            &[3.0, 1.0, 2.0, 4.0, 3.0, 1.0, 2.0, 4.0, 0.2, 0.3, 0.4],
            &one(relative_uncertainty_power_model(&x, &x, &u)),
        );
        let mut cs = [T::ZERO; 3];
        let b = uncertainty_budget(
            &Builtin(1),
            &x,
            &u,
            &nu,
            None,
            t(0.9),
            &mut [Dual::constant(T::ZERO); 3],
            &mut cs,
        )
        .unwrap();
        same(
            17,
            &[
                1.0, 0.9, 3.0, 1.0, 2.0, 4.0, 3.0, 0.2, 0.3, 0.4, 3.0, 8.0, 9.0, 10.0,
            ],
            &[
                b.y,
                b.combined_standard_uncertainty,
                b.effective_degrees_of_freedom,
                b.coverage_factor,
                b.expanded_uncertainty,
                cs[0],
                cs[1],
                cs[2],
            ],
        );
        let d = ricemath_gum::Distribution::Normal {
            mean: t(2.0),
            standard_deviation: T::ZERO,
        };
        let mut values = vec![T::ZERO; 20_000];
        let s = monte_carlo_fixed(
            &Builtin(0),
            &[d],
            &mut SplitMix(42),
            t(0.9),
            &mut [T::ZERO],
            &mut values[..20],
        )
        .unwrap();
        same(
            15,
            &[0.0, 0.9, f64::from_bits(42), 20.0, 1.0, 0.0, 2.0, 0.0, 0.0],
            &summary(s),
        );
        let s = monte_carlo_fixed_correlated(
            &Builtin(0),
            &[t(2.0)],
            &[t(0.5)],
            &mut SplitMix(42),
            t(0.9),
            &mut [T::ZERO; 3],
            &mut values[..20],
        )
        .unwrap();
        same(
            31,
            &[0.0, 0.9, f64::from_bits(42), 20.0, 1.0, 2.0, 0.5],
            &summary(s),
        );
        let r = monte_carlo_adaptive(
            &Builtin(0),
            &[d],
            &mut SplitMix(42),
            t(0.9),
            2,
            &mut [T::ZERO],
            &mut values,
        )
        .unwrap();
        let mut expected = summary(r.summary).to_vec();
        expected.extend([t(20_000.0), t(2.0), r.numerical_tolerance]);
        same(
            16,
            &[
                0.0,
                0.9,
                f64::from_bits(42),
                20_000.0,
                2.0,
                1.0,
                0.0,
                2.0,
                0.0,
                0.0,
            ],
            &expected,
        );
    }
    #[test]
    fn remaining_functions_give_core_bits() {
        remaining_calls::<f64>();
        remaining_calls::<f32>();
    }
    fn remaining_errors<T: Float>() {
        for (f, args, code, field) in [
            (32, &[][..], 257, "values"),
            (
                15,
                &[0.0, 2.0, 0.0, 2.0, 1.0, 0.0, 2.0, 0.0, 0.0],
                1025,
                "p",
            ),
            (38, &[-1.0], 257, "half_width"),
            (21, &[1.0, 1.0, -1.0], 513, "u"),
        ] {
            STATE.with(|s| s.borrow_mut().args = args.to_vec());
            assert_eq!(run::<T>(f), code, "function {f}");
            STATE.with(|s| {
                let s = s.borrow();
                assert!(s.result.is_empty());
                assert_eq!(
                    &s.detail.field[..field.len()],
                    field
                        .as_bytes()
                        .iter()
                        .map(|b| c_char::from_ne_bytes([*b]))
                        .collect::<Vec<_>>()
                );
            });
        }
        for f in [
            7, 11, 13, 15, 16, 17, 21, 22, 23, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 31, 99,
        ] {
            STATE.with(|s| {
                let mut s = s.borrow_mut();
                s.args.clear();
                s.result.push(1.0);
            });
            assert_eq!(run::<T>(f), 100, "function {f}");
            assert_eq!(rm_gum_wasm_result_len(), 0);
        }
    }
    #[test]
    fn remaining_errors_and_bad_counts() {
        remaining_errors::<f64>();
        remaining_errors::<f32>();
    }
    #[test]
    fn each_function_gives_the_core_bits() {
        all::<f64>();
        all::<f32>();
        model_calls::<f64>();
        model_calls::<f32>();
    }
    #[test]
    fn core_errors_give_the_c_code_and_detail() {
        let mut out = vec![1.0];
        let bad: [(u32, &[f64]); 8] = [
            (1, &[2.0]),
            (3, &[0.9, -1.0]),
            (8, &[2.0, 1.0, 1.0, 1.0]),
            (14, &[9.0, 0.0, 1.0, 0.0, 0.0]),
            (18, &[0.0]),
            (19, &[0.0, 5.0, 0.0, 1.0]),
            (20, &[0.0, 1.0, 1.0, -1.0]),
            (26, &[2.0, 0.5]),
        ];
        for (f, args) in bad {
            let Err(Fault::Core(fault)) = call::<f64>(f, args, &mut out) else {
                panic!("function {f}")
            };
            assert_eq!(fault.detail().code & 255, 1, "function {f}");
            assert_eq!(out.len(), 0);
        }
        let Err(Fault::Core(fault)) = call::<f64>(1, &[2.0], &mut out) else {
            panic!()
        };
        assert_eq!(
            (fault.detail().code, fault.detail().field[0]),
            (257, i8::try_from(b'p').unwrap())
        );
    }
    #[test]
    fn a_wrong_call_gives_100_and_an_empty_result() {
        let mut out = vec![1.0];
        for (f, args) in [
            (0_u32, &[][..]),
            (0, &[1.0, 2.0]),
            (99, &[1.0]),
            (7, &[1.0, 2.0]),
            (8, &[5.0, 1.0]),
            (24, &[-1.0]),
        ] {
            assert!(
                matches!(call::<f64>(f, args, &mut out), Err(Fault::BadCall(_))),
                "function {f}"
            );
            assert_eq!(out.len(), 0);
        }
        assert!(matches!(
            call::<f64>(0, &vec![0.0; MAX_VALUES + 1], &mut out),
            Err(Fault::BadCall(_))
        ));
        assert_eq!(rm_gum_wasm_args(0), rm_gum_wasm_args(0));
        assert_eq!(
            (
                rm_gum_wasm_call(0),
                rm_gum_wasm_call_f32(99),
                rm_gum_wasm_result_len()
            ),
            (100, 100, 0)
        );
        assert_eq!(rm_gum_wasm_args(u32::try_from(MAX_VALUES).unwrap() + 1), 0);
    }
    #[test]
    fn exports_run_a_call() {
        rm_gum_wasm_args(1);
        STATE.with(|s| s.borrow_mut().args[0] = 0.3);
        assert_eq!((rm_gum_wasm_call(0), rm_gum_wasm_result_len()), (0, 1));
        assert_eq!(
            STATE.with(|s| s.borrow().result[0].to_bits()),
            normal_cdf(0.3_f64).unwrap().to_bits()
        );
        assert_eq!(rm_gum_wasm_function_count(), 43);
    }
    #[test]
    fn function_names_match_the_c_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        let starts = [
            "scalar! {",
            "slices! {",
            "bits! {",
            "monte_carlo! {",
            "summary!(",
            "sample!(",
        ];
        let lines = source
            .lines()
            .filter(|l| starts.iter().any(|s| l.starts_with(s)))
            .count();
        assert_eq!(lines, C_EXPORT_COUNT);
        let appended = 26;
        assert_eq!(C_EXPORT_COUNT + appended, FUNCTION_NAMES.len());
        assert_eq!(FUNCTION_NAMES.get(12).copied(), Some(c"uniform_open"));
    }
}
