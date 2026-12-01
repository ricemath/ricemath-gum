//! The fixture reader and the replay helper, shared by every test file.
//!
//! Declare it as `mod common;` in a test file that starts with `#![cfg(test)]` (after its
//! `//!` doc): that attribute lets the test-only lint settings of `tools/lint/clippy.toml`
//! (unwrap, expect, panic, indexing) apply to every item of the test file and of this module,
//! not only to the `#[test]` functions. [`replay`] runs one function over all
//! its rows of `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32). The rules of the
//! routes O and X are written in the header of each fixture file and in the doc of [`replay`].
//! The helper collects every failed check and panics at the end with the text `failed rows`
//! and the list. `tests/replay_guard.rs` proves that the helper rejects wrong results.
//!
//! A function under test is given as a closure `|variant, n, args|`: `variant` is the text of
//! the column `variant` (`-`, or a text that the stub doc of the function defines, for example
//! `sum/c1`), `n` is the number in the column `n` (the length of the first slice argument; 0
//! for `-`) and `args` holds the numbers of the column `args` in their order. Examples:
//! `|_, n, a| combined_standard_uncertainty(&a[..n], &a[n..])`,
//! `|_, _, a| normal_cdf(a[0])`.
//!
//! Only [`replay`] and [`Report`] are visible to the test files: a test file uses both, so no
//! item here is unused in any test file (the lint `dead_code` is a gate error).

use std::fs;
use std::path::PathBuf;

use ricemath_gum::{Error, Float};

/// One fixture file: the column names and the data rows (the header lines `#` are skipped).
struct Table {
    name: String,
    columns: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    /// Reads `tests/fixtures/values.tsv` (f64) or `values_f32.tsv` (f32).
    fn read<T: Float>() -> Self {
        let name = if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        };
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns: Vec<String> = lines
            .next()
            .unwrap_or_else(|| panic!("{name}: no column line"))
            .split('\t')
            .map(str::to_string)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|l| {
                let f: Vec<String> = l.split('\t').map(str::to_string).collect();
                assert_eq!(f.len(), columns.len(), "{name}: bad row {l:?}");
                f
            })
            .collect();
        Self {
            name: name.to_string(),
            columns,
            rows,
        }
    }

    /// The index of a column.
    fn col(&self, column: &str) -> usize {
        self.columns
            .iter()
            .position(|c| c == column)
            .unwrap_or_else(|| panic!("{}: no column {column}", self.name))
    }
}

/// A number field (`nan`, `inf`, `-inf` and shortest round-trip decimal text).
fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

/// An optional number field (`-` is none).
fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

/// `err <= bound` (false for NaN): the form of every bound check of the helper.
fn within(err: f64, bound: f64) -> bool {
    err <= bound
}

/// What a replay did. A test compares the counts with the numbers of the fixture.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Report {
    /// The rows of the function.
    pub(crate) rows: usize,
    /// The rows that must give an error (`NoValue`, `NoConvergence` or `InvalidInput`).
    pub(crate) error_rows: usize,
    /// The rows with a route X value.
    pub(crate) x_rows: usize,
    /// The largest route O error of the rows with the unit `eps`, in units of `eps * scale`
    /// of its row (the bound of a row is `k` in these units).
    pub(crate) worst: f64,
}

/// Checks the result `got` of one row against the error column; returns the failure text.
fn check_error<T: Float>(error: &str, got: &Result<T, Error>) -> Option<String> {
    let ok = match error.strip_prefix("InvalidInput:") {
        Some(want) => matches!(got, Err(Error::InvalidInput { name, .. }) if *name == want),
        None if error == "NoValue" => matches!(got, Err(Error::NoValue { .. })),
        None if error == "NoConvergence" => matches!(got, Err(Error::NoConvergence { .. })),
        None => false,
    };
    (!ok).then(|| format!("expected {error}, got {got:?}"))
}

/// The column indices of a fixture table.
struct Cols {
    function: usize,
    variant: usize,
    n: usize,
    args: usize,
    error: usize,
    unit: usize,
    o: usize,
    scale: usize,
    k: usize,
    x: usize,
}

impl Cols {
    fn of(t: &Table) -> Self {
        Self {
            function: t.col("function"),
            variant: t.col("variant"),
            n: t.col("n"),
            args: t.col("args"),
            error: t.col("error"),
            unit: t.col("unit"),
            o: t.col("o"),
            scale: t.col("scale"),
            k: t.col("k"),
            x: t.col("x"),
        }
    }
}

/// Checks the result `got` of one row; adds the failures to `failures`.
fn check_row<T: Float>(
    r: &[String],
    c: &Cols,
    at: &str,
    got: Result<T, Error>,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    if r[c.error] != "-" {
        report.error_rows += 1;
        if let Some(why) = check_error(&r[c.error], &got) {
            failures.push(format!("{at}: {why}"));
        }
        return;
    }
    let o = num(&r[c.o]);
    let y = match got {
        Ok(y) => y.to_f64(),
        Err(err) => {
            failures.push(format!("{at}: expected {o:e}, got the error {err:?}"));
            return;
        }
    };
    if o.is_infinite() {
        if y.to_bits() != o.to_bits() {
            failures.push(format!("{at}: route O: got {y:e}, oracle {o}"));
        }
        return;
    }
    let unit = match r[c.unit].as_str() {
        "eps" => T::EPSILON.to_f64() * num(&r[c.scale]),
        "abs" => num(&r[c.scale]),
        other => panic!("{at}: bad unit {other}"),
    };
    let bound = num(&r[c.k]) * unit;
    if r[c.unit] == "eps" && unit > 0.0 {
        report.worst = report.worst.max((y - o).abs() / unit);
    }
    let exact = bound <= 0.0 && y.to_bits() == o.to_bits();
    if !exact && !within((y - o).abs(), bound) {
        failures.push(format!(
            "{at}: route O: got {y:e}, oracle {o:e}, error {:e}, bound {bound:e}",
            (y - o).abs()
        ));
    }
    if let Some(x) = opt(&r[c.x]) {
        report.x_rows += 1;
        if !within((y - x).abs(), bound + (x - o).abs()) {
            failures.push(format!("{at}: route X: got {y:e}, x {x:e}"));
        }
    }
}

/// Replays every row of `function` through `f(variant, n, args)`.
///
/// - Column `error`: `NoValue` must give `Error::NoValue`, `NoConvergence` must give
///   `Error::NoConvergence`, and `InvalidInput:<name>` must give `Error::InvalidInput` with
///   that name.
/// - Route O, other rows: the bound is `k * eps * scale` (column `unit` = `eps`; `eps` is the
///   machine epsilon of the type) or `k * scale` (`unit` = `abs`: a statistical bound of a
///   Monte Carlo row). The check is `|y - o| <= bound`; a row with an infinite `o` must give
///   exactly `o`, and a row with the bound 0 must give exactly `o`.
/// - Route X: `|y - x| <= bound + |x - o|` where the row has an `x`.
///
/// Panics with the list of failed rows, and when the function has no row.
pub(crate) fn replay<T: Float, F: Fn(&str, usize, &[T]) -> Result<T, Error>>(
    function: &str,
    f: F,
) -> Report {
    let t = Table::read::<T>();
    let c = Cols::of(&t);
    let mut report = Report::default();
    let mut failures = Vec::new();
    for r in t.rows.iter().filter(|r| r[c.function] == function) {
        report.rows += 1;
        let n: usize = if r[c.n] == "-" {
            0
        } else {
            r[c.n]
                .parse()
                .unwrap_or_else(|e| panic!("bad n {:?}: {e}", r[c.n]))
        };
        let args: Vec<T> = if r[c.args] == "-" {
            Vec::new()
        } else {
            r[c.args].split(',').map(|v| T::from_f64(num(v))).collect()
        };
        let at = format!(
            "{} {function} variant={} n={n} args={}",
            t.name, r[c.variant], r[c.args]
        );
        let got = f(&r[c.variant], n, &args);
        check_row(r, &c, &at, got, &mut report, &mut failures);
    }
    assert!(report.rows > 0, "{}: no rows of {function}", t.name);
    assert!(
        failures.is_empty(),
        "{}: {} failed rows:\n{}",
        t.name,
        failures.len(),
        failures.join("\n")
    );
    report
}
