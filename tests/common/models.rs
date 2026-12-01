//! The measurement models of the fixtures, shared by the test files that need a model
//! (`#[path = "common/models.rs"] mod models;` in a file that starts with `#![cfg(test)]`).
//!
//! `tools/oracle/models.py` holds the same models for the oracle. The column `variant` of a
//! fixture row starts with the model name (the text before the first `/`).
//! `tests/models.rs` (seed) checks every model against the oracle values of the rows
//! `model_value`.

use ricemath_gum::{Float, Model, Scalar};

/// The models of the fixtures. The inputs are `x0, x1, ...`.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TestModel {
    /// `linear`: `x0 + 2 x1 - 3 x2`.
    Linear,
    /// `product`: `x0 x1 / x2`.
    Product,
    /// `power`: `x0^2 sqrt(x1) / x2^3`.
    Power,
    /// `decay`: `x0 exp(-(x1 x2))`.
    Decay,
    /// `trig`: `x0 sin(x1) + cos(x0 x1)`.
    Trig,
    /// `log_ratio`: `x2 ln(x0 / x1)`.
    LogRatio,
    /// `gauge`: `(x0 (1 + x1 x2) + x3) / (1 + x4 x2)` (a length at a reference temperature).
    Gauge,
    /// `product2`: `x0 x1`.
    Product2,
    /// `first`: `x0`.
    First,
    /// `square`: `x0 x0`.
    Square,
}

impl TestModel {
    /// The model named by the text before the first `/` of `variant`.
    pub(crate) fn from_name(variant: &str) -> Self {
        match variant.split('/').next().unwrap_or(variant) {
            "linear" => Self::Linear,
            "product" => Self::Product,
            "power" => Self::Power,
            "decay" => Self::Decay,
            "trig" => Self::Trig,
            "log_ratio" => Self::LogRatio,
            "gauge" => Self::Gauge,
            "product2" => Self::Product2,
            "first" => Self::First,
            "square" => Self::Square,
            other => panic!("not a model: {other}"),
        }
    }
}

impl<T: Float> Model<T> for TestModel {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        let k = |v: f64| S::constant(T::from_f64(v));
        match (self, x) {
            (Self::Linear, [a, b, c]) => *a + k(2.0) * *b - k(3.0) * *c,
            (Self::Product, [a, b, c]) => *a * *b / *c,
            (Self::Power, [a, b, c]) => a.powi(2) * b.sqrt() / c.powi(3),
            (Self::Decay, [a, b, c]) => *a * (-(*b * *c)).exp(),
            (Self::Trig, [a, b]) => *a * b.sin() + (*a * *b).cos(),
            (Self::LogRatio, [a, b, c]) => *c * (*a / *b).ln(),
            (Self::Gauge, [a, b, c, d, e]) => (*a * (k(1.0) + *b * *c) + *d) / (k(1.0) + *e * *c),
            (Self::Product2, [a, b]) => *a * *b,
            (Self::First, [a]) => *a,
            (Self::Square, [a]) => *a * *a,
            _ => k(f64::NAN),
        }
    }
}
