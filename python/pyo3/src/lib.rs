// Copyright (c) 2026 Kevin J. Rice
//! The pyo3 module `pyrmathgum._native_pyo3`: the ricemath-gum core for Python callers.
//!
//! The exception classes have the names, bases, fields and status numbers of
//! `python/pyrmathgum/_errors.py` (the ctypes layer). A core [`Error`] becomes the status number
//! that the C library returns for it, and the status selects the class that the ctypes layer
//! raises for that status.

use pyo3::exceptions::{PyArithmeticError, PyException, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyTuple};
use ricemath_gum::Error;

mod functions;
mod keep;

/// The status of success.
const OK: i32 = 0;
/// The status kind of an invalid input.
const INVALID_INPUT: i32 = 1;
/// The status kind of a function without a value.
const NO_VALUE: i32 = 2;
/// The status kind of an iteration that did not converge.
const NO_CONVERGENCE: i32 = 3;
/// The status kind of a null pointer.
const NULL_POINTER: i32 = 4;
/// The status kind of a caught panic.
const PANIC: i32 = 5;
/// The status kind of an error variant unknown to this version.
const UNKNOWN_ERROR: i32 = 6;
/// The first status that carries an argument position.
const POSITION_BASE: i32 = 256;

/// The fields of the detail record: attribute name and the bit of `set` that marks it.
const FIELDS: [(&str, u32); 5] = [
    ("expected", 1),
    ("found", 2),
    ("index", 4),
    ("expected_value", 8),
    ("found_value", 16),
];

/// The error classes: name, Python base (after `GumError`), document and status kind.
const CLASSES: [(&str, Base, &str, Option<i32>); 6] = [
    (
        "InvalidInputError",
        Base::Value,
        "The input is invalid (kind 1).",
        Some(INVALID_INPUT),
    ),
    (
        "NoValueError",
        Base::Arithmetic,
        "The function has no value (kind 2).",
        Some(NO_VALUE),
    ),
    (
        "NoConvergenceError",
        Base::Arithmetic,
        "An iteration did not converge (kind 3).",
        Some(NO_CONVERGENCE),
    ),
    (
        "NullPointerError",
        Base::Value,
        "A required pointer is null (kind 4).",
        Some(NULL_POINTER),
    ),
    (
        "PanicError",
        Base::Arithmetic,
        "A panic was caught (kind 5).",
        Some(PANIC),
    ),
    (
        "UnknownError",
        Base::Arithmetic,
        "An error variant unknown to this version (kind 6).",
        None,
    ),
];

/// The built-in base class of an error class.
#[derive(Clone, Copy, Debug)]
enum Base {
    /// `ValueError`.
    Value,
    /// `ArithmeticError`.
    Arithmetic,
}

/// The detail record of an error: the fields of the C `rm_gum_error_detail`.
#[pyclass(module = "pyrmathgum._native_pyo3", get_all, set_all)]
#[derive(Clone, Debug, Default)]
struct Detail {
    /// The status code.
    code: i32,
    /// The bits of the number fields that hold a value.
    set: u32,
    /// The expected count.
    expected: u64,
    /// The found count.
    found: u64,
    /// The index of the failed element.
    index: u64,
    /// The expected value.
    expected_value: f64,
    /// The found value.
    found_value: f64,
    /// The core input name.
    field: String,
    /// What is wrong.
    reason: String,
}

#[pymethods]
impl Detail {
    /// Make an empty detail record (all fields zero or empty).
    #[new]
    fn new() -> Self {
        Self::default()
    }
}

/// Return the low-byte status kind (as `rm_gum_error_kind`).
const fn error_kind(code: i32) -> i32 {
    code & 255
}

/// Return the name of the status kind (as `rm_gum_error_kind_name`).
const fn error_kind_name(code: i32) -> &'static str {
    match error_kind(code) {
        OK => "ok",
        INVALID_INPUT => "invalid_input",
        NO_VALUE => "no_value",
        NO_CONVERGENCE => "no_convergence",
        NULL_POINTER => "null_pointer",
        PANIC => "panic",
        UNKNOWN_ERROR => "unknown_error",
        _ => "unknown",
    }
}

/// Return the status of a core error, as the C library computes it: an invalid input carries
/// the position (1-based, above the low byte) of its name in `inputs` when it is there.
fn status_of(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => inputs
            .iter()
            .position(|input| input == name)
            .and_then(|i| i32::try_from(i + 1).ok())
            .map_or(INVALID_INPUT, |p| p * POSITION_BASE + INVALID_INPUT),
        Error::NoValue { .. } => NO_VALUE,
        Error::NoConvergence { .. } => NO_CONVERGENCE,
        _ => UNKNOWN_ERROR,
    }
}

/// Return the detail record of a core error.
fn detail_of(e: &Error, code: i32) -> Detail {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Detail {
        code,
        field: field.to_owned(),
        reason: reason.to_owned(),
        ..Detail::default()
    }
}

/// Return the name of the class that the ctypes layer raises for a status.
fn class_name(code: i32) -> &'static str {
    let kind = error_kind(code);
    CLASSES
        .iter()
        .find(|(_, _, _, k)| *k == Some(kind))
        .map_or("UnknownError", |(name, _, _, _)| name)
}

/// Make the Python exception of a status and its detail record.
fn error_for(module: &Bound<'_, PyModule>, code: i32, detail: Detail) -> PyResult<PyErr> {
    let class = module.getattr(class_name(code))?;
    let value = class.call1((code, Bound::new(module.py(), detail)?))?;
    Ok(PyErr::from_value(value))
}

/// Convert a core error into the Python exception that the ctypes layer raises for its status.
pub(crate) fn convert(module: &Bound<'_, PyModule>, e: &Error, inputs: &[&str]) -> PyErr {
    let code = status_of(e, inputs);
    error_for(module, code, detail_of(e, code)).unwrap_or_else(|err| err)
}

/// Read a text field of a detail record: a C record holds bytes, a pyo3 record a string.
fn text(value: &Bound<'_, PyAny>) -> PyResult<String> {
    match value.cast::<PyBytes>() {
        Ok(bytes) => Ok(String::from_utf8_lossy(bytes.as_bytes()).into_owned()),
        Err(_) => value.extract(),
    }
}

/// `GumError.__init__`: copy the fields of `detail`; a number field is None when `set` does not
/// mark it (as `python/pyrmathgum/_errors.py`).
#[pyfunction]
fn gum_error_init(this: &Bound<'_, PyAny>, status: i32, detail: &Bound<'_, PyAny>) -> PyResult<()> {
    let py = this.py();
    let kind_name = error_kind_name(status);
    let name = text(&detail.getattr("field")?)?;
    let reason = text(&detail.getattr("reason")?)?;
    this.setattr("status", status)?;
    this.setattr("kind", error_kind(status))?;
    this.setattr("kind_name", kind_name)?;
    this.setattr("name", &name)?;
    this.setattr("reason", &reason)?;
    let position = (status >= POSITION_BASE).then_some((status >> 8) - 1);
    this.setattr("position", position)?;
    let set: u32 = detail.getattr("set")?.extract()?;
    for (attribute, bit) in FIELDS {
        if set & bit == 0 {
            this.setattr(attribute, py.None())?;
        } else {
            this.setattr(attribute, detail.getattr(attribute)?)?;
        }
    }
    let message = format!("{kind_name}: {name}: {reason}");
    py.get_type::<PyException>()
        .getattr("__init__")?
        .call1((this, message))?;
    Ok(())
}

/// Make a class with the built-in `type(name, bases, namespace)`.
fn make_class<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
    init: Option<&Bound<'py, PyAny>>,
) -> PyResult<Bound<'py, PyAny>> {
    let py = module.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", "pyrmathgum._native_pyo3")?;
    namespace.set_item("__qualname__", name)?;
    namespace.set_item("__doc__", doc)?;
    if let Some(init) = init {
        namespace.set_item("__init__", init)?;
    }
    let class = py
        .import("builtins")?
        .getattr("type")?
        .call1((name, bases, namespace))?;
    module.add(name, &class)?;
    Ok(class)
}

/// Raise the class of `status` with an empty detail record (a test hook for each C status).
#[pyfunction]
#[pyo3(pass_module)]
fn raise_status(module: &Bound<'_, PyModule>, status: i32) -> PyResult<()> {
    Err(error_for(
        module,
        status,
        Detail {
            code: status,
            ..Detail::default()
        },
    )?)
}

/// Raise the converted core error of `kind` (1 invalid input, 2 no value, 3 no convergence);
/// an invalid input names the argument at `position` (0-based) of the inputs `c`, `u`, `r`, or
/// an unknown name when `position` is None (a test hook for the Rust error mapping).
#[pyfunction]
#[pyo3(pass_module, signature = (kind, position = None))]
fn raise_error(module: &Bound<'_, PyModule>, kind: i32, position: Option<usize>) -> PyResult<()> {
    const INPUTS: [&str; 3] = ["c", "u", "r"];
    let e = match kind {
        INVALID_INPUT => Error::InvalidInput {
            name: position
                .and_then(|p| INPUTS.get(p))
                .copied()
                .unwrap_or("other"),
            reason: "must be finite",
        },
        NO_VALUE => Error::NoValue {
            reason: "the result is above the largest value",
        },
        NO_CONVERGENCE => Error::NoConvergence {
            reason: "the iteration did not converge",
        },
        _ => return Err(PyValueError::new_err("kind must be 1, 2 or 3")),
    };
    Err(convert(module, &e, &INPUTS))
}

/// The module `pyrmathgum._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    module.add("POSITION_BASE", POSITION_BASE)?;
    module.add_class::<Detail>()?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_error, module)?)?;
    let init = wrap_pyfunction!(gum_error_init, module)?;
    let init = py
        .import("functools")?
        .getattr("partialmethod")?
        .call1((init,))?;
    let gum_error = make_class(
        module,
        "GumError",
        &PyTuple::new(py, [py.get_type::<PyException>()])?,
        "Base class: a status code and its detail record.",
        Some(&init),
    )?;
    let kinds = PyDict::new(py);
    for (name, base, doc, kind) in CLASSES {
        let base = match base {
            Base::Value => py.get_type::<PyValueError>().into_any(),
            Base::Arithmetic => py.get_type::<PyArithmeticError>().into_any(),
        };
        let class = make_class(
            module,
            name,
            &PyTuple::new(py, [&gum_error, &base])?,
            doc,
            None,
        )?;
        if let Some(kind) = kind {
            kinds.set_item(kind, class)?;
        }
    }
    module.add("KINDS", kinds)?;
    functions::register(module)
}
