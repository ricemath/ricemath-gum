// Copyright (c) 2026 Kevin J. Rice
//! The public functions of the ctypes layer (`python/pyrmathgum/_functions.py`), grouped by the
//! source module of the core. Each function has the name and parameter names of the ctypes
//! function, in an f64 form and an `_f32` form. Slice inputs go through the buffer protocol (or a
//! sequence of numbers); an output slice is written back as the ctypes layer writes it. The GIL
//! is released around the core call. An error raises the class that the ctypes layer raises.
//!
//! Functions with a Python callback (`sample`, `sensitivity_coefficients`, `mixed_derivatives`,
//! `second_order_standard_uncertainty`, `monte_carlo_*` and `uncertainty_budget`) are not here
//! yet; `pyrmathgum` takes them from the ctypes layer.

use pyo3::IntoPyObjectExt;
use pyo3::buffer::{Element, PyBuffer};
use pyo3::prelude::*;
use pyo3::types::PySlice;
use ricemath_gum::{Error, Float};

use crate::convert;

/// A real type of the core that crosses the Python boundary.
pub(crate) trait Real: Float + Element + Copy + Send + Sync + 'static {
    /// The `struct` format code of the type (for `memoryview.cast`).
    const FORMAT: &'static str;
    /// Convert a Python number.
    fn number(value: &Bound<'_, PyAny>) -> PyResult<Self>;
    /// Convert a sequence of Python numbers.
    fn numbers(value: &Bound<'_, PyAny>) -> PyResult<Vec<Self>>;
    /// Convert to a Python float.
    fn python(self, py: Python<'_>) -> PyResult<Py<PyAny>>;
}

/// Implement [`Real`] for one primitive type.
macro_rules! real {
    ($t:ty, $format:literal) => {
        impl Real for $t {
            const FORMAT: &'static str = $format;
            fn number(value: &Bound<'_, PyAny>) -> PyResult<Self> {
                value.extract()
            }
            fn numbers(value: &Bound<'_, PyAny>) -> PyResult<Vec<Self>> {
                value.extract()
            }
            fn python(self, py: Python<'_>) -> PyResult<Py<PyAny>> {
                self.into_py_any(py)
            }
        }
    };
}
real!(f64, "d");
real!(f32, "f");

/// Read a slice input: a buffer of the type, a bytes-like buffer (cast to the type) or a
/// sequence of numbers.
fn read<T: Real>(value: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    let py = value.py();
    if let Ok(buffer) = PyBuffer::<T>::get(value) {
        return buffer.to_vec(py);
    }
    if let Ok(view) = py
        .import("builtins")?
        .getattr("memoryview")?
        .call1((value,))
    {
        let cast = view.call_method1("cast", (T::FORMAT,))?;
        return PyBuffer::<T>::get(&cast)?.to_vec(py);
    }
    T::numbers(value)
}

/// Write an output slice back into the caller object: in place into a writable buffer of the
/// type and length, else by slice assignment (`value[:] = data`, as the ctypes layer does).
fn write<T: Real>(value: &Bound<'_, PyAny>, data: &[T]) -> PyResult<()> {
    let py = value.py();
    if let Ok(buffer) = PyBuffer::<T>::get(value) {
        if !buffer.readonly() && buffer.item_count() == data.len() {
            return buffer.copy_from_slice(py, data);
        }
    }
    let mut list = Vec::with_capacity(data.len());
    for x in data {
        list.push(x.python(py)?);
    }
    value.set_item(PySlice::full(py), list)
}

/// Run `f` without the GIL and convert its error with the C argument names `names`.
fn run<T: Send>(
    module: &Bound<'_, PyModule>,
    names: &[&str],
    f: impl Send + FnOnce() -> Result<T, Error>,
) -> PyResult<T> {
    module
        .py()
        .detach(f)
        .map_err(|e| convert(module, &e, names))
}

/// Make the f64 and `_f32` functions of a core function with scalar parameters.
macro_rules! scalar {
    ($f64:ident, $f32:ident, $core:path, ($($p:ident: $k:ident),*), [$($c:literal),*]) => {
        scalar!(@one $f64, f64, $core, ($($p: $k),*), [$($c),*]);
        scalar!(@one $f32, f32, $core, ($($p: $k),*), [$($c),*]);
    };
    (@one $name:ident, $r:ty, $core:path, ($($p:ident: $k:ident),*), [$($c:literal),*]) => {
        #[doc = concat!("`", stringify!($name), "`: see `", stringify!($core), "` of the core.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        fn $name(module: &Bound<'_, PyModule>, $($p: scalar!(@ty $k, $r)),*) -> PyResult<$r> {
            run(module, &[$($c),*], move || $core($($p),*))
        }
    };
    (@ty R, $r:ty) => { $r };
    (@ty M, $r:ty) => { u32 };
}

/// Make the f64 and `_f32` functions of a generic body `$body::<T>(module, args)`.
macro_rules! pair {
    ($f64:ident, $f32:ident, $body:ident, ($($p:ident),*)) => {
        pair!(@one $f64, f64, $body, ($($p),*));
        pair!(@one $f32, f32, $body, ($($p),*));
    };
    (@one $name:ident, $r:ty, $body:ident, ($($p:ident),*)) => {
        #[doc = concat!("`", stringify!($name), "`: see `", stringify!($body), "`.")]
        #[pyfunction]
        #[pyo3(pass_module, signature = ($($p),*))]
        fn $name(module: &Bound<'_, PyModule>, $($p: &Bound<'_, PyAny>),*) -> PyResult<Py<PyAny>> {
            $body::<$r>(module, $($p),*)
        }
    };
}

// --- normal ---
scalar!(normal_cdf, normal_cdf_f32, ricemath_gum::normal::normal_cdf, (z: R), ["z", "out"]);
scalar!(
    normal_quantile,
    normal_quantile_f32,
    ricemath_gum::normal::normal_quantile,
    (p: R),
    ["p", "out"]
);

// --- student_t ---
scalar!(
    student_t_cdf,
    student_t_cdf_f32,
    ricemath_gum::student_t::student_t_cdf,
    (t: R, nu: R),
    ["t", "nu", "out"]
);
scalar!(
    student_t_quantile,
    student_t_quantile_f32,
    ricemath_gum::student_t::student_t_quantile,
    (p: R, nu: R),
    ["p", "nu", "out"]
);

// --- coverage ---
scalar!(
    coverage_factor,
    coverage_factor_f32,
    ricemath_gum::coverage::coverage_factor,
    (p: R, nu: R),
    ["p", "nu", "out"]
);
scalar!(
    expanded_uncertainty,
    expanded_uncertainty_f32,
    ricemath_gum::coverage::expanded_uncertainty,
    (u_c: R, p: R, nu: R),
    ["u_c", "p", "nu", "out"]
);
scalar!(
    coverage_probability,
    coverage_probability_f32,
    ricemath_gum::coverage::coverage_probability,
    (k: R, nu: R),
    ["k", "nu", "out"]
);
scalar!(
    coverage_factor_trapezoidal,
    coverage_factor_trapezoidal_f32,
    ricemath_gum::coverage::coverage_factor_trapezoidal,
    (p: R, beta: R),
    ["p", "beta", "out"]
);
scalar!(
    coverage_probability_trapezoidal,
    coverage_probability_trapezoidal_f32,
    ricemath_gum::coverage::coverage_probability_trapezoidal,
    (k: R, beta: R),
    ["k", "beta", "out"]
);
scalar!(
    coverage_factor_arcsine,
    coverage_factor_arcsine_f32,
    ricemath_gum::coverage::coverage_factor_arcsine,
    (p: R),
    ["p", "out"]
);
scalar!(
    coverage_region_probability,
    coverage_region_probability_f32,
    ricemath_gum::coverage::coverage_region_probability,
    (k: R, m: M),
    ["k", "m", "out"]
);
scalar!(
    coverage_region_factor,
    coverage_region_factor_f32,
    ricemath_gum::coverage::coverage_region_factor,
    (p: R, m: M),
    ["p", "m", "out"]
);

// --- welch ---
scalar!(
    type_b_degrees_of_freedom,
    type_b_degrees_of_freedom_f32,
    ricemath_gum::welch::type_b_degrees_of_freedom,
    (relative_uncertainty: R),
    ["relative_uncertainty", "out"]
);
scalar!(
    type_b_rectangular,
    type_b_rectangular_f32,
    ricemath_gum::welch::type_b_rectangular,
    (half_width: R),
    ["half_width", "out"]
);
scalar!(
    type_b_triangular,
    type_b_triangular_f32,
    ricemath_gum::welch::type_b_triangular,
    (half_width: R),
    ["half_width", "out"]
);
scalar!(
    type_b_arcsine,
    type_b_arcsine_f32,
    ricemath_gum::welch::type_b_arcsine,
    (half_width: R),
    ["half_width", "out"]
);
scalar!(
    type_b_trapezoidal,
    type_b_trapezoidal_f32,
    ricemath_gum::welch::type_b_trapezoidal,
    (half_width: R, beta: R),
    ["half_width", "beta", "out"]
);
scalar!(
    type_b_curvilinear_trapezoidal,
    type_b_curvilinear_trapezoidal_f32,
    ricemath_gum::welch::type_b_curvilinear_trapezoidal,
    (half_width: R, d: R),
    ["half_width", "d", "out"]
);

/// `effective_degrees_of_freedom(c, u, nu)`.
fn welch_satterthwaite<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
    nu: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (c, u, nu) = (read::<T>(c)?, read::<T>(u)?, read::<T>(nu)?);
    let names = ["c", "c_len", "u", "u_len", "nu", "nu_len", "out"];
    let y = run(module, &names, || {
        ricemath_gum::welch::effective_degrees_of_freedom(&c, &u, &nu)
    })?;
    y.python(module.py())
}
pair!(
    effective_degrees_of_freedom,
    effective_degrees_of_freedom_f32,
    welch_satterthwaite,
    (c, u, nu)
);

// --- sampling ---
/// `uniform_open(bits)`: the open-interval uniform of 64 random bits (no error).
#[pyfunction]
#[pyo3(signature = (bits))]
fn uniform_open(bits: u64) -> f64 {
    ricemath_gum::sampling::uniform_open(bits)
}
/// `uniform_open_f32(bits)`: the open-interval uniform of 64 random bits (no error).
#[pyfunction]
#[pyo3(signature = (bits))]
fn uniform_open_f32(bits: u64) -> f32 {
    ricemath_gum::sampling::uniform_open(bits)
}

// --- combine ---
/// `combined_standard_uncertainty(c, u)`.
fn combined<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (c, u) = (read::<T>(c)?, read::<T>(u)?);
    let names = ["c", "c_len", "u", "u_len", "out"];
    let y = run(module, &names, || {
        ricemath_gum::combine::combined_standard_uncertainty(&c, &u)
    })?;
    y.python(module.py())
}
pair!(
    combined_standard_uncertainty,
    combined_standard_uncertainty_f32,
    combined,
    (c, u)
);

/// `combined_standard_uncertainty_correlated(c, u, r)`.
fn correlated<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
    r: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (c, u, r) = (read::<T>(c)?, read::<T>(u)?, read::<T>(r)?);
    let names = ["c", "c_len", "u", "u_len", "r", "r_len", "out"];
    let y = run(module, &names, || {
        ricemath_gum::combine::combined_standard_uncertainty_correlated(&c, &u, &r)
    })?;
    y.python(module.py())
}
pair!(
    combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_correlated_f32,
    correlated,
    (c, u, r)
);

/// `combined_standard_uncertainty_covariance(c, v)`.
fn covariance<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    v: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (c, v) = (read::<T>(c)?, read::<T>(v)?);
    let names = ["c", "c_len", "v", "v_len", "out"];
    let y = run(module, &names, || {
        ricemath_gum::combine::combined_standard_uncertainty_covariance(&c, &v)
    })?;
    y.python(module.py())
}
pair!(
    combined_standard_uncertainty_covariance,
    combined_standard_uncertainty_covariance_f32,
    covariance,
    (c, v)
);

/// `output_covariance(c, m, v, out)`: writes `out` and returns 0.
fn out_covariance<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    v: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (c, m, v) = (read::<T>(c)?, m.extract::<usize>()?, read::<T>(v)?);
    let mut data = read::<T>(out)?;
    let names = [
        "c",
        "c_len",
        "m",
        "v",
        "v_len",
        "out",
        "covariance_len",
        "result",
    ];
    run(module, &names, || {
        ricemath_gum::combine::output_covariance(&c, m, &v, &mut data)
    })?;
    write(out, &data)?;
    0_u32.into_py_any(module.py())
}
pair!(
    output_covariance,
    output_covariance_f32,
    out_covariance,
    (c, m, v, out)
);

/// `output_correlation(u_y, m, out)`: writes `out` and returns 0.
fn out_correlation<T: Real>(
    module: &Bound<'_, PyModule>,
    u_y: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (u_y, m) = (read::<T>(u_y)?, m.extract::<usize>()?);
    let mut data = read::<T>(out)?;
    let names = ["u_y", "u_y_len", "m", "out", "correlation_len", "result"];
    run(module, &names, || {
        ricemath_gum::combine::output_correlation(&u_y, m, &mut data)
    })?;
    write(out, &data)?;
    0_u32.into_py_any(module.py())
}
pair!(
    output_correlation,
    output_correlation_f32,
    out_correlation,
    (u_y, m, out)
);

// --- budget ---
/// `uncertainty_contributions(c, u, out)` and `contribution_shares(c, u, out)`.
fn contributions<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
    shares: bool,
) -> PyResult<Py<PyAny>> {
    let (c, u) = (read::<T>(c)?, read::<T>(u)?);
    let mut data = read::<T>(out)?;
    let names = [
        "c",
        "c_len",
        "u",
        "u_len",
        "out",
        "contributions_len",
        "result",
    ];
    let y = run(module, &names, || {
        if shares {
            ricemath_gum::budget::contribution_shares(&c, &u, &mut data)
        } else {
            ricemath_gum::budget::uncertainty_contributions(&c, &u, &mut data)
        }
    })?;
    write(out, &data)?;
    y.python(module.py())
}
/// `uncertainty_contributions(c, u, out)`.
fn absolute<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    contributions::<T>(module, c, u, out, false)
}
/// `contribution_shares(c, u, out)`.
fn shares<T: Real>(
    module: &Bound<'_, PyModule>,
    c: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
    out: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    contributions::<T>(module, c, u, out, true)
}
pair!(
    uncertainty_contributions,
    uncertainty_contributions_f32,
    absolute,
    (c, u, out)
);
pair!(
    contribution_shares,
    contribution_shares_f32,
    shares,
    (c, u, out)
);

/// `relative_uncertainty_power_model(p, x, u)`.
fn power_model<T: Real>(
    module: &Bound<'_, PyModule>,
    p: &Bound<'_, PyAny>,
    x: &Bound<'_, PyAny>,
    u: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (p, x, u) = (read::<T>(p)?, read::<T>(x)?, read::<T>(u)?);
    let names = ["p", "p_len", "x", "x_len", "u", "u_len", "out"];
    let y = run(module, &names, || {
        ricemath_gum::budget::relative_uncertainty_power_model(&p, &x, &u)
    })?;
    y.python(module.py())
}
pair!(
    relative_uncertainty_power_model,
    relative_uncertainty_power_model_f32,
    power_model,
    (p, x, u)
);

// --- summary ---
/// Convert reals to a Python tuple of floats.
fn tuple<T: Real>(py: Python<'_>, values: &[T]) -> PyResult<Py<PyAny>> {
    let mut list = Vec::with_capacity(values.len());
    for x in values {
        list.push(x.python(py)?);
    }
    pyo3::types::PyTuple::new(py, list)?.into_py_any(py)
}

/// `type_a_evaluation(values)`: mean, standard deviation, standard uncertainty, degrees of
/// freedom.
fn type_a<T: Real>(module: &Bound<'_, PyModule>, values: &Bound<'_, PyAny>) -> PyResult<Py<PyAny>> {
    let values = read::<T>(values)?;
    let a = run(module, &["values", "values_len", "out"], || {
        ricemath_gum::summary::type_a_evaluation(&values)
    })?;
    let fields = [
        a.mean,
        a.standard_deviation,
        a.standard_uncertainty,
        a.degrees_of_freedom,
    ];
    tuple(module.py(), &fields)
}
pair!(type_a_evaluation, type_a_evaluation_f32, type_a, (values));

/// `type_a_covariance_of_means(x, y)` and `type_a_correlation(x, y)`.
fn paired<T: Real>(
    module: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
    correlation: bool,
) -> PyResult<Py<PyAny>> {
    let (x, y) = (read::<T>(x)?, read::<T>(y)?);
    let names = ["x", "x_len", "y", "y_len", "out"];
    let r = run(module, &names, || {
        if correlation {
            ricemath_gum::summary::type_a_correlation(&x, &y)
        } else {
            ricemath_gum::summary::type_a_covariance_of_means(&x, &y)
        }
    })?;
    r.python(module.py())
}
/// `type_a_covariance_of_means(x, y)`.
fn means<T: Real>(
    module: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    paired::<T>(module, x, y, false)
}
/// `type_a_correlation(x, y)`.
fn correlation<T: Real>(
    module: &Bound<'_, PyModule>,
    x: &Bound<'_, PyAny>,
    y: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    paired::<T>(module, x, y, true)
}
pair!(
    type_a_covariance_of_means,
    type_a_covariance_of_means_f32,
    means,
    (x, y)
);
pair!(
    type_a_correlation,
    type_a_correlation_f32,
    correlation,
    (x, y)
);

/// `mc_summary(values, p)`: sorts `values` in place and returns the six summary numbers.
fn summary<T: Real>(
    module: &Bound<'_, PyModule>,
    values: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let mut data = read::<T>(values)?;
    let p = T::number(p)?;
    let s = run(module, &["values", "values_len", "p", "out"], || {
        ricemath_gum::summary::mc_summary(&mut data, p)
    })?;
    write(values, &data)?;
    let fields = [
        s.mean,
        s.standard_uncertainty,
        s.symmetric_low,
        s.symmetric_high,
        s.shortest_low,
        s.shortest_high,
    ];
    tuple(module.py(), &fields)
}
pair!(mc_summary, mc_summary_f32, summary, (values, p));

/// `gum_validation(y, u_expanded, low, high, u_mc, significant_digits)`: `d_low`, `d_high`,
/// `delta` and 1 when passed, else 0.
fn validation<T: Real>(
    module: &Bound<'_, PyModule>,
    y: &Bound<'_, PyAny>,
    u_expanded: &Bound<'_, PyAny>,
    low: &Bound<'_, PyAny>,
    high: &Bound<'_, PyAny>,
    u_mc: &Bound<'_, PyAny>,
    significant_digits: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (y, u_expanded, low) = (T::number(y)?, T::number(u_expanded)?, T::number(low)?);
    let (high, u_mc) = (T::number(high)?, T::number(u_mc)?);
    let digits = significant_digits.extract::<u32>()?;
    let names = [
        "y",
        "u_expanded",
        "low",
        "high",
        "u_mc",
        "significant_digits",
        "out",
    ];
    let v = run(module, &names, || {
        ricemath_gum::summary::gum_validation(y, u_expanded, low, high, u_mc, digits)
    })?;
    let passed = if v.passed { T::ONE } else { T::ZERO };
    tuple(module.py(), &[v.d_low, v.d_high, v.delta, passed])
}
pair!(
    gum_validation,
    gum_validation_f32,
    validation,
    (y, u_expanded, low, high, u_mc, significant_digits)
);

/// `mc_multivariate_summary(values, m, estimate, covariance)`: writes the outputs, returns 0.
fn multivariate<T: Real>(
    module: &Bound<'_, PyModule>,
    values: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    estimate: &Bound<'_, PyAny>,
    covariance: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (data, m) = (read::<T>(values)?, m.extract::<usize>()?);
    let (mut e, mut v) = (read::<T>(estimate)?, read::<T>(covariance)?);
    let names = [
        "values",
        "values_len",
        "m",
        "estimate",
        "estimate_len",
        "covariance",
        "covariance_len",
        "out",
    ];
    run(module, &names, || {
        ricemath_gum::summary::mc_multivariate_summary(&data, m, &mut e, &mut v)
    })?;
    write(estimate, &e)?;
    write(covariance, &v)?;
    0_u32.into_py_any(module.py())
}
pair!(
    mc_multivariate_summary,
    mc_multivariate_summary_f32,
    multivariate,
    (values, m, estimate, covariance)
);

/// `mc_coverage_region_factor(values, m, estimate, covariance, p, work)`.
fn region<T: Real>(
    module: &Bound<'_, PyModule>,
    values: &Bound<'_, PyAny>,
    m: &Bound<'_, PyAny>,
    estimate: &Bound<'_, PyAny>,
    covariance: &Bound<'_, PyAny>,
    p: &Bound<'_, PyAny>,
    work: &Bound<'_, PyAny>,
) -> PyResult<Py<PyAny>> {
    let (data, m) = (read::<T>(values)?, m.extract::<usize>()?);
    let (e, v, p) = (read::<T>(estimate)?, read::<T>(covariance)?, T::number(p)?);
    let mut w = read::<T>(work)?;
    let names = [
        "values",
        "values_len",
        "m",
        "estimate",
        "estimate_len",
        "covariance",
        "covariance_len",
        "p",
        "work",
        "work_len",
        "out",
    ];
    let k = run(module, &names, || {
        ricemath_gum::summary::mc_coverage_region_factor(&data, m, &e, &v, p, &mut w)
    })?;
    write(work, &w)?;
    k.python(module.py())
}
pair!(
    mc_coverage_region_factor,
    mc_coverage_region_factor_f32,
    region,
    (values, m, estimate, covariance, p, work)
);

/// Add each function of this file to `module`.
pub(crate) fn register(module: &Bound<'_, PyModule>) -> PyResult<()> {
    macro_rules! add {
        ($($f:ident),* $(,)?) => {
            $(module.add_function(wrap_pyfunction!($f, module)?)?;)*
        };
    }
    add!(
        normal_cdf,
        normal_cdf_f32,
        normal_quantile,
        normal_quantile_f32,
        student_t_cdf,
        student_t_cdf_f32,
        student_t_quantile,
        student_t_quantile_f32,
        coverage_factor,
        coverage_factor_f32,
        expanded_uncertainty,
        expanded_uncertainty_f32,
        coverage_probability,
        coverage_probability_f32,
        coverage_factor_trapezoidal,
        coverage_factor_trapezoidal_f32,
        coverage_probability_trapezoidal,
        coverage_probability_trapezoidal_f32,
        coverage_factor_arcsine,
        coverage_factor_arcsine_f32,
        coverage_region_probability,
        coverage_region_probability_f32,
        coverage_region_factor,
        coverage_region_factor_f32,
        type_b_degrees_of_freedom,
        type_b_degrees_of_freedom_f32,
        type_b_rectangular,
        type_b_rectangular_f32,
        type_b_triangular,
        type_b_triangular_f32,
        type_b_arcsine,
        type_b_arcsine_f32,
        type_b_trapezoidal,
        type_b_trapezoidal_f32,
        type_b_curvilinear_trapezoidal,
        type_b_curvilinear_trapezoidal_f32,
        effective_degrees_of_freedom,
        effective_degrees_of_freedom_f32,
        uniform_open,
        uniform_open_f32,
        combined_standard_uncertainty,
        combined_standard_uncertainty_f32,
        combined_standard_uncertainty_correlated,
        combined_standard_uncertainty_correlated_f32,
        combined_standard_uncertainty_covariance,
        combined_standard_uncertainty_covariance_f32,
        output_covariance,
        output_covariance_f32,
        output_correlation,
        output_correlation_f32,
        uncertainty_contributions,
        uncertainty_contributions_f32,
        contribution_shares,
        contribution_shares_f32,
        relative_uncertainty_power_model,
        relative_uncertainty_power_model_f32,
        type_a_evaluation,
        type_a_evaluation_f32,
        type_a_covariance_of_means,
        type_a_covariance_of_means_f32,
        type_a_correlation,
        type_a_correlation_f32,
        mc_summary,
        mc_summary_f32,
        gum_validation,
        gum_validation_f32,
        mc_multivariate_summary,
        mc_multivariate_summary_f32,
        mc_coverage_region_factor,
        mc_coverage_region_factor_f32,
    );
    Ok(())
}
