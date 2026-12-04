//! Deterministic replay report for all public functions, for f64 followed by f32.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;
use core::cell::RefCell;
use core::fmt::Write;
use models::TestModel;
use ricemath_gum::{
    Budget, Derivatives, Distribution, Dual, Error, Float, Jet, McSummary, Model, RandomSource,
    Scalar, combined_standard_uncertainty, combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_covariance, coverage_factor, coverage_probability,
    effective_degrees_of_freedom, expanded_uncertainty, mc_summary, mixed_derivatives,
    monte_carlo_adaptive, monte_carlo_fixed, normal_cdf, normal_quantile, sample,
    second_order_standard_uncertainty, sensitivity_coefficients, student_t_cdf, student_t_quantile,
    type_b_degrees_of_freedom, uncertainty_budget, uniform_open,
};
use rng::SplitMix64;
impl RandomSource for SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}
fn budget<T: Float>(variant: &str, n: usize, a: &[T]) -> Result<T, Error> {
    let parts: Vec<_> = variant.split('/').collect();
    let model = TestModel::from_name(parts[0]);
    let nu = &a[2 * n..3 * n];
    let r = (parts[1] == "corr").then(|| &a[3 * n..3 * n + n * n]);
    let p = a[a.len() - 1];
    let mut work = vec![
        Dual {
            value: T::ZERO,
            derivative: T::ZERO
        };
        n
    ];
    let mut c = vec![T::ZERO; n];
    let b: Budget<T> =
        uncertainty_budget(&model, &a[..n], &a[n..2 * n], nu, r, p, &mut work, &mut c)?;
    assert_eq!(
        report_bits(b.expanded_uncertainty),
        report_bits(b.coverage_factor * b.combined_standard_uncertainty)
    );
    assert_eq!(
        report_bits(b.coverage_factor),
        report_bits(coverage_factor(p, b.effective_degrees_of_freedom).unwrap())
    );
    if nu.iter().all(|v| !v.is_finite()) {
        assert_eq!(
            report_bits(b.coverage_factor),
            report_bits(coverage_factor(p, T::INFINITY).unwrap())
        );
    }
    Ok(match parts[2] {
        "y" => b.y,
        "uc" => b.combined_standard_uncertainty,
        "nu_eff" => b.effective_degrees_of_freedom,
        "k" => b.coverage_factor,
        "U" => b.expanded_uncertainty,
        other => panic!("unknown budget field: {other}"),
    })
}
fn sensitivity<T: Float>(v: &str, _: usize, a: &[T]) -> Result<T, Error> {
    let model = TestModel::from_name(v);
    let mut work = vec![Dual::constant(T::ZERO); a.len()];
    let mut c = vec![T::ZERO; a.len()];
    let y = sensitivity_coefficients(&model, a, &mut work, &mut c)?;
    let field = v.rsplit('/').next().unwrap();
    if field == "y" {
        assert_eq!(y.to_f64().to_bits(), model.eval(a).to_f64().to_bits());
        Ok(y)
    } else {
        Ok(c[field[1..].parse::<usize>().unwrap()])
    }
}
fn derivatives<T: Float>(v: &str, _: usize, a: &[T]) -> Result<T, Error> {
    let mut parts = v.split('/');
    let model = TestModel::from_name(parts.next().unwrap());
    let i = parts.next().unwrap()[1..].parse().unwrap();
    let j = parts.next().unwrap()[1..].parse().unwrap();
    let mut work = vec![
        Jet {
            coefficients: [T::ZERO; 10]
        };
        a.len()
    ];
    let d: Derivatives<T> = mixed_derivatives(&model, a, i, j, &mut work)?;
    Ok(match parts.next().unwrap() {
        "value" => d.value,
        "d_i" => d.d_i,
        "d_j" => d.d_j,
        "d_ii" => d.d_ii,
        "d_ij" => d.d_ij,
        "d_jj" => d.d_jj,
        "d_iii" => d.d_iii,
        "d_iij" => d.d_iij,
        "d_ijj" => d.d_ijj,
        "d_jjj" => d.d_jjj,
        field => panic!("unknown field {field}"),
    })
}
fn second_order<T: Float>(v: &str, n: usize, a: &[T]) -> Result<T, Error> {
    let model = TestModel::from_name(v);
    let mut work = vec![
        Jet {
            coefficients: [T::ZERO; 10],
        };
        n
    ];
    second_order_standard_uncertainty(&model, &a[..n], &a[n..], &mut work)
}
fn draw_sample<T: Float>(v: &str, _: usize, a: &[T]) -> Result<T, Error> {
    let parts: Vec<_> = v.split('/').collect();
    let d = distribution(parts[0], a);
    let seed = parts[2][1..].parse::<u64>().unwrap();
    let index = parts[3][1..].parse::<usize>().unwrap();
    let mut rng = SplitMix64::new(seed);
    let mut last = T::ZERO;
    for _ in 0..=index {
        last = sample(&d, &mut rng)?;
    }
    Ok(last)
}
fn distribution<T: Float>(name: &str, a: &[T]) -> Distribution<T> {
    match name {
        "normal" => Distribution::Normal {
            mean: a[0],
            standard_deviation: a[1],
        },
        "rectangular" => Distribution::Rectangular {
            lower: a[0],
            upper: a[1],
        },
        "triangular" => Distribution::Triangular {
            lower: a[0],
            mode: a[1],
            upper: a[2],
        },
        "arcsine" => Distribution::Arcsine {
            lower: a[0],
            upper: a[1],
        },
        "student_t" => Distribution::StudentT {
            mean: a[0],
            scale: a[1],
            degrees_of_freedom: a[2],
        },
        _ => panic!("unknown distribution {name}"),
    }
}
fn field_of<T: Float>(summary: &McSummary<T>, field: &str) -> T {
    match field {
        "mean" => summary.mean,
        "u" => summary.standard_uncertainty,
        "sym_low" => summary.symmetric_low,
        "sym_high" => summary.symmetric_high,
        "short_low" => summary.shortest_low,
        "short_high" => summary.shortest_high,
        _ => panic!("unknown field {field}"),
    }
}
/// Golden set of the module doc: `w = frac((k + 1) * 0.6180339887498949)`, `v = a + b w^3`.
fn golden<T: Float>(m: u32, a: f64, b: f64) -> Vec<T> {
    let mut values = Vec::with_capacity(usize::try_from(m).expect("M fits usize"));
    for k in 0..m {
        let x = f64::from(k + 1) * 0.618_033_988_749_894_9;
        let w = x - x.floor();
        let v = a + b * ((w * w) * w);
        values.push(T::from_f64(v));
    }
    values
}
fn replay_mc<T: Float>(variant: &str, n: usize, args: &[T]) -> Result<T, Error> {
    let (set, field) = variant.split_once('/').expect("variant is set/field");
    let (mut values, p) = if let Some(text) = set.strip_prefix('g') {
        let m: u32 = text.parse().expect("golden count");
        let a = args.get(1).expect("a").to_f64();
        let b = args.get(2).expect("b").to_f64();
        let p = *args.get(3).expect("p");
        (golden(m, a, b), p)
    } else {
        let p = *args.get(n).expect("p");
        (args[..n].to_vec(), p)
    };
    let summary = mc_summary(&mut values, p)?;
    Ok(field_of(&summary, field))
}
fn distributions<T: Float>(names: &str, args: &[T]) -> Vec<Distribution<T>> {
    let mut a = args.iter().copied();
    names
        .split('.')
        .map(|name| {
            let lower = a.next().unwrap();
            let upper = a.next().unwrap();
            match name {
                "normal" => Distribution::Normal {
                    mean: lower,
                    standard_deviation: upper,
                },
                "rectangular" => Distribution::Rectangular { lower, upper },
                "triangular" => Distribution::Triangular {
                    lower,
                    mode: upper,
                    upper: a.next().unwrap(),
                },
                "arcsine" => Distribution::Arcsine { lower, upper },
                "student_t" => Distribution::StudentT {
                    mean: lower,
                    scale: upper,
                    degrees_of_freedom: a.next().unwrap(),
                },
                _ => panic!("unknown distribution {name}"),
            }
        })
        .collect()
}
// Each fixture field of a seeded run uses the same summary. Keep only the last
// case in memory, with every simulation input in its key (including float bits).
struct SummaryCase<T> {
    run: String,
    n: usize,
    args: Vec<u64>,
    result: Result<McSummary<T>, Error>,
}
struct SummaryReplay<T> {
    last: Option<SummaryCase<T>>,
}
impl<T: Float> SummaryReplay<T> {
    fn field(
        &mut self,
        variant: &str,
        n: usize,
        args: &[T],
        compute: impl FnOnce() -> Result<McSummary<T>, Error>,
    ) -> Result<T, Error> {
        let (run, field) = variant.rsplit_once('/').unwrap();
        let matches = self.last.as_ref().is_some_and(|case| {
            case.run == run
                && case.n == n
                && case.args.len() == args.len()
                && case
                    .args
                    .iter()
                    .copied()
                    .eq(args.iter().copied().map(report_bits))
        });
        if !matches {
            self.last = Some(SummaryCase {
                run: run.to_string(),
                n,
                args: args.iter().copied().map(report_bits).collect(),
                result: compute(),
            });
        }
        self.last
            .as_ref()
            .unwrap()
            .result
            .map(|s| field_of(&s, field))
    }
}
fn monte_carlo<T: Float>(
    adaptive: bool,
    variant: &str,
    n: usize,
    args: &[T],
) -> Result<McSummary<T>, Error> {
    let parts: Vec<_> = variant.split('/').collect();
    let inputs = distributions(parts[1], args);
    let mut rng = SplitMix64::new(parts[2][1..].parse().unwrap());
    let mut x = vec![T::ZERO; n];
    let p = *args.last().unwrap();
    let capacity = if adaptive {
        400_000
    } else {
        parts[3][1..].parse().unwrap()
    };
    let mut y = vec![T::ZERO; capacity];
    let m = TestModel::from_name(variant);
    if adaptive {
        let digits = parts[3][1..].parse().unwrap();
        Ok(monte_carlo_adaptive(&m, &inputs, &mut rng, p, digits, &mut x, &mut y)?.summary)
    } else {
        monte_carlo_fixed(&m, &inputs, &mut rng, p, &mut x, &mut y)
    }
}
fn report_bits<T: Float>(value: T) -> u64 {
    value.to_f64().to_bits()
}
fn report<T: Float>(json: &mut String, kind: &str) {
    macro_rules! row {
        ($name:ident, $adapter:expr) => {{
            let r = common::replay::<T, _>(stringify!($name), $adapter);
            writeln!(json,
                "  {{\"function\": \"{}\", \"type\": \"{}\", \"rows\": {}, \"error_rows\": {}, \"x_rows\": {}, \"worst\": {:.3e}}},",
                stringify!($name), kind, r.rows, r.error_rows, r.x_rows, r.worst).unwrap();
        }};
    }
    row!(uncertainty_budget, budget::<T>);
    row!(combined_standard_uncertainty, |_, n, a| {
        combined_standard_uncertainty(&a[..n], &a[n..])
    });
    row!(combined_standard_uncertainty_correlated, |_, n, a| {
        let end = (2 * n).min(a.len());
        combined_standard_uncertainty_correlated(&a[..n], &a[n..end], &a[end..])
    });
    row!(combined_standard_uncertainty_covariance, |_, n, a| {
        combined_standard_uncertainty_covariance(&a[..n], &a[n..])
    });
    row!(coverage_factor, |_, _, a| coverage_factor(a[0], a[1]));
    row!(expanded_uncertainty, |_, _, a| expanded_uncertainty(
        a[0], a[1], a[2]
    ));
    row!(coverage_probability, |_, _, a| coverage_probability(
        a[0], a[1]
    ));
    row!(sensitivity_coefficients, sensitivity::<T>);
    row!(mixed_derivatives, derivatives::<T>);
    for adaptive in [false, true] {
        let replay = RefCell::new(SummaryReplay { last: None });
        let adapter = |v: &str, n, a: &[T]| {
            replay
                .borrow_mut()
                .field(v, n, a, || monte_carlo(adaptive, v, n, a))
        };
        if adaptive {
            row!(monte_carlo_adaptive, adapter);
        } else {
            row!(monte_carlo_fixed, adapter);
        }
    }
    row!(normal_cdf, |_, _, a| normal_cdf(a[0]));
    row!(normal_quantile, |_, _, a| normal_quantile(a[0]));
    row!(uniform_open, |v, _, _| Ok(uniform_open::<T>(
        v[1..].parse().unwrap()
    )));
    row!(sample, draw_sample::<T>);
    row!(second_order_standard_uncertainty, second_order::<T>);
    row!(student_t_cdf, |_, _, a| student_t_cdf(a[0], a[1]));
    row!(student_t_quantile, |_, _, a| student_t_quantile(a[0], a[1]));
    row!(mc_summary, replay_mc::<T>);
    row!(effective_degrees_of_freedom, |_, n, a| {
        let end = (2 * n).min(a.len());
        effective_degrees_of_freedom(&a[..n], &a[n..end], &a[end..])
    });
    row!(type_b_degrees_of_freedom, |_, _, a| {
        type_b_degrees_of_freedom(a[0])
    });
}
#[test]
fn monte_carlo_fields_reuse_one_simulation() {
    fn check<T: Float>() {
        let mut replay = SummaryReplay { last: None };
        let mut calls = 0;
        for (index, field) in [
            "mean",
            "u",
            "sym_low",
            "sym_high",
            "short_low",
            "short_high",
        ]
        .into_iter()
        .enumerate()
        {
            let got = replay.field(
                &format!("first/normal/s21/d2/{field}"),
                1,
                &[T::ONE],
                || {
                    calls += 1;
                    Ok(McSummary {
                        mean: T::ZERO,
                        standard_uncertainty: T::ONE,
                        symmetric_low: T::TWO,
                        symmetric_high: T::from_u32(3),
                        shortest_low: T::from_u32(4),
                        shortest_high: T::from_u32(5),
                    })
                },
            );
            assert_eq!(
                report_bits(got.unwrap()),
                report_bits(T::from_u32(u32::try_from(index).unwrap()))
            );
        }
        assert_eq!(calls, 1, "all summary fields must share one simulation");
    }
    check::<f64>();
    check::<f32>();
}
#[test]
fn monte_carlo_cache_separates_inputs_and_preserves_errors() {
    fn check<T: Float>() {
        let mut replay = SummaryReplay { last: None };
        let mut calls = 0;
        let error = Error::NoConvergence { reason: "test" };
        let mut run = |variant: &str, n, args: &[T], expected_calls| {
            assert_eq!(
                replay.field(variant, n, args, || {
                    calls += 1;
                    Err(error)
                }),
                Err(error)
            );
            assert_eq!(calls, expected_calls);
        };
        let base = "first/normal/s21/d2/mean";
        run(base, 1, &[T::ZERO], 1);
        run("first/normal/s21/d2/u", 1, &[T::ZERO], 1);
        run(base, 1, &[-T::ZERO], 2);
        run(base, 1, &[T::ONE], 3);
        run(base, 2, &[T::ONE], 4);
        run(base, 2, &[T::ONE, T::ONE], 5);
        run("first/normal/s22/d2/mean", 2, &[T::ONE, T::ONE], 6);
        run("first/normal/s22/d3/mean", 2, &[T::ONE, T::ONE], 7);
        run("linear/normal/s22/d3/mean", 2, &[T::ONE, T::ONE], 8);
        run("linear/rectangular/s22/d3/mean", 2, &[T::ONE, T::ONE], 9);
    }
    check::<f64>();
    check::<f32>();
}
#[test]
fn report_matches_the_committed_file() {
    let mut json = String::from("[\n");
    report::<f64>(&mut json, "f64");
    report::<f32>(&mut json, "f32");
    assert_eq!(json.lines().count(), 43);
    json.truncate(json.len() - 2);
    json.push_str("\n]\n");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/validation-report.json");
    if std::env::var("GUM_WRITE_REPORT").is_ok_and(|value| value == "1") {
        std::fs::write(&path, &json).unwrap();
    }
    assert_eq!(json, std::fs::read_to_string(path).unwrap());
}
