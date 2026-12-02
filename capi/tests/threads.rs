//! Four threads call the C library with their own contexts and get the single-thread results.
#![cfg(test)]
#[path = "../../tests/common/models.rs"]
mod models;
#[path = "../../tests/common/rng.rs"]
mod rng;
use core::{ffi::c_void, ptr};
use ricemath_gum::Model;
use ricemath_gum_capi::*;

/// The random source of one call: the generator and the count of numbers drawn.
struct Source {
    rng: rng::SplitMix64,
    draws: u64,
}
unsafe extern "C" fn random(ctx: *mut c_void) -> u64 {
    // SAFETY: each call supplies a live Source that only this thread uses.
    let s = unsafe { &mut *ctx.cast::<Source>() };
    s.draws += 1;
    s.rng.next()
}
unsafe extern "C" fn model(x: *const f64, n: usize, ctx: *mut c_void) -> f64 {
    // SAFETY: the adapter passes n readable numbers; the context is a live TestModel.
    let (x, m) = unsafe {
        (
            core::slice::from_raw_parts(x, n),
            &*ctx.cast::<models::TestModel>(),
        )
    };
    m.eval(x)
}
enum Call {
    Quantile(f64, f64),
    Sample(Vec<RmGumDistribution<f64>>, u64),
    Fixed(
        models::TestModel,
        Vec<RmGumDistribution<f64>>,
        u64,
        usize,
        usize,
        f64,
    ),
}
/// The status, the bits of the result, the count of draws and the detail of one call.
type Outcome = (i32, Vec<u64>, u64, RmGumErrorDetail);

fn distributions(names: &str, args: &[f64]) -> Vec<RmGumDistribution<f64>> {
    let mut offset = 0;
    names
        .split('.')
        .map(|name| {
            let kind = match name {
                "normal" => RM_GUM_DIST_NORMAL,
                "rectangular" => RM_GUM_DIST_RECTANGULAR,
                "triangular" => RM_GUM_DIST_TRIANGULAR,
                "arcsine" => RM_GUM_DIST_ARCSINE,
                "student_t" => RM_GUM_DIST_STUDENT_T,
                _ => panic!("unknown distribution {name}"),
            };
            let third = matches!(name, "triangular" | "student_t");
            let d = RmGumDistribution {
                a: args[offset],
                b: args[offset + 1],
                c: if third { args[offset + 2] } else { 0.0 },
                kind,
            };
            offset += if third { 3 } else { 2 };
            d
        })
        .collect()
}
fn rows() -> Vec<Call> {
    let mut lines = include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'));
    let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
    let col = |name| columns.iter().position(|c| *c == name).unwrap();
    let mut calls = Vec::new();
    let mut cases = std::collections::BTreeSet::new();
    for line in lines {
        let f: Vec<_> = line.split('\t').collect();
        let args: Vec<f64> = if f[col("args")] == "-" {
            Vec::new()
        } else {
            f[col("args")]
                .split(',')
                .map(|s| s.parse().unwrap())
                .collect()
        };
        let parts: Vec<_> = f[col("variant")].split('/').collect();
        match f[col("function")] {
            "student_t_quantile" => calls.push(Call::Quantile(args[0], args[1])),
            "sample" => calls.push(Call::Sample(
                distributions(parts[0], &args),
                parts[2][1..].parse().unwrap(),
            )),
            "monte_carlo_fixed" if cases.insert(parts[..4].join("/")) => calls.push(Call::Fixed(
                models::TestModel::from_name(parts[0]),
                distributions(parts[1], &args),
                parts[2][1..].parse().unwrap(),
                parts[3][1..].parse().unwrap(),
                f[col("n")].parse().unwrap(),
                *args.last().unwrap(),
            )),
            _ => {}
        }
    }
    calls
}
fn run(call: &Call) -> Outcome {
    let mut d = RmGumErrorDetail {
        code: -1,
        set: 9,
        expected: 9,
        found: 9,
        index: 9,
        expected_value: 9.0,
        found_value: 9.0,
        field: [7; 32],
        reason: [7; 128],
    };
    let source = |seed| Source {
        rng: rng::SplitMix64::new(seed),
        draws: 0,
    };
    let (status, bits, draws) = match call {
        Call::Quantile(p, nu) => {
            let mut out = -123.0;
            // SAFETY: out and detail are live and disjoint.
            let s = unsafe { rm_gum_student_t_quantile(*p, *nu, &raw mut out, &raw mut d) };
            (s, vec![out.to_bits()], 0)
        }
        Call::Sample(dist, seed) => {
            let (mut out, mut src) = (-123.0, source(*seed));
            // SAFETY: all storage and the context are live and disjoint.
            let s = unsafe {
                rm_gum_sample(
                    &dist[0],
                    Some(random),
                    ptr::from_mut(&mut src).cast(),
                    &raw mut out,
                    &raw mut d,
                )
            };
            (s, vec![out.to_bits()], src.draws)
        }
        Call::Fixed(m, dist, seed, count, n, p) => {
            let (mut x, mut values, mut src, mut m) =
                (vec![0.0; *n], vec![0.0; *count], source(*seed), *m);
            let mut out = RmGumMcSummary {
                mean: -123.0,
                standard_uncertainty: -123.0,
                symmetric_low: -123.0,
                symmetric_high: -123.0,
                shortest_low: -123.0,
                shortest_high: -123.0,
            };
            // SAFETY: callbacks have live contexts of this call; buffers and output are disjoint.
            let s = unsafe {
                rm_gum_monte_carlo_fixed(
                    Some(model),
                    (&raw mut m).cast(),
                    dist.as_ptr(),
                    dist.len(),
                    Some(random),
                    ptr::from_mut(&mut src).cast(),
                    *p,
                    x.as_mut_ptr(),
                    x.len(),
                    values.as_mut_ptr(),
                    values.len(),
                    &raw mut out,
                    &raw mut d,
                )
            };
            let mut bits: Vec<u64> = [
                out.mean,
                out.standard_uncertainty,
                out.symmetric_low,
                out.symmetric_high,
                out.shortest_low,
                out.shortest_high,
            ]
            .map(f64::to_bits)
            .to_vec();
            bits.extend(x.iter().chain(&values).map(|v| v.to_bits()));
            (s, bits, src.draws)
        }
    };
    (status, bits, draws, d)
}
#[test]
fn threads_match_single_thread() {
    let calls = rows();
    assert!(calls.len() > 400, "{} calls", calls.len());
    let expected: Vec<Outcome> = calls.iter().map(run).collect();
    std::thread::scope(|scope| {
        for t in 0..4 {
            let (calls, expected) = (&calls, &expected);
            scope.spawn(move || {
                let start = t * calls.len() / 4;
                for round in 0..3 {
                    for k in 0..calls.len() {
                        let i = (start + k) % calls.len();
                        let got = run(&calls[i]);
                        assert!(
                            got == expected[i],
                            "thread {t} round {round} call {i}: status {} vs {}, draws {} vs {}",
                            got.0,
                            expected[i].0,
                            got.2,
                            expected[i].2
                        );
                    }
                }
            });
        }
    });
    println!(
        "{} calls in the single run, 4 threads x 3 rounds",
        calls.len()
    );
}
