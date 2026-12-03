//! Native bits for fixture calls expressible by the numbered WebAssembly ABI.
use core::error::Error;
use core::str::FromStr;
type Result<T> = core::result::Result<T, Box<dyn Error>>;
use ricemath_gum::{Float, RandomSource, sample};
use ricemath_gum_capi::{RmGumDistribution, distribution_of};
use ricemath_gum_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

fn parse<T: FromStr>(s: &str) -> Result<T> {
    s.parse()
        .map_err(|_| format!("bad fixture number: {s}").into())
}
fn field<'a>(r: &[&'a str], i: usize) -> &'a str {
    r.get(i).copied().unwrap_or("-")
}
fn numbers(s: &str) -> Result<Vec<f64>> {
    s.split(',').filter(|v| *v != "-").map(parse).collect()
}
fn length(n: usize) -> Result<f64> {
    Ok(f64::from(u32::try_from(n)?))
}
fn pack(a: &[f64], cuts: &[usize], prefix: &[f64]) -> Result<Vec<f64>> {
    let (mut out, mut start) = (prefix.to_vec(), 0);
    for &n in cuts {
        out.push(length(n)?);
        out.extend(a.get(start..start + n).ok_or("short fixture arguments")?);
        start += n;
    }
    out.extend(a.iter().skip(start));
    Ok(out)
}
fn part(a: &[f64], start: usize, n: usize) -> Result<&[f64]> {
    Ok(a.get(start..start + n).ok_or("short fixture arguments")?)
}
fn word(s: &str) -> Result<f64> {
    Ok(f64::from_bits(parse(s)?))
}
fn model(name: &str) -> Result<Option<f64>> {
    ["first", "product2", "square"]
        .iter()
        .position(|v| *v == name)
        .map(length)
        .transpose()
}
fn kind(name: &str) -> Result<i32> {
    let n = [
        "normal",
        "rectangular",
        "triangular",
        "arcsine",
        "student_t",
    ]
    .iter()
    .position(|v| *v == name)
    .ok_or("distribution")?;
    Ok(i32::try_from(n)?)
}
struct Random(u64);
impl RandomSource for Random {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
}
fn sample_args<T: Float>(v: &[&str], a: &[f64]) -> Result<Vec<f64>> {
    let name = field(v, 0);
    let k = kind(name)?;
    let mut params = a.to_vec();
    params.resize(3, 0.0);
    let mut rng = Random(parse(field(v, 2).trim_start_matches('s'))?);
    let d = distribution_of(&RmGumDistribution {
        kind: k,
        a: T::from_f64(*params.first().ok_or("a")?),
        b: T::from_f64(*params.get(1).ok_or("b")?),
        c: T::from_f64(*params.get(2).ok_or("c")?),
    });
    for _ in 0..parse::<usize>(field(v, 3).trim_start_matches('i'))? {
        sample(&d?, &mut rng)?;
    }
    let mut out = vec![f64::from(k)];
    out.extend(params);
    out.push(f64::from_bits(rng.0));
    Ok(out)
}
fn original<T: Float>(r: &[&str]) -> Result<Option<Vec<f64>>> {
    let (f, v, n, a) = (
        field(r, 0),
        field(r, 1).split('/').collect::<Vec<_>>(),
        parse::<usize>(field(r, 2).replace('-', "0").as_str())?,
        numbers(field(r, 3))?,
    );
    let mut out = Vec::new();
    match f {
        "model_value" | "splitmix64" | "uncertainty_budget" => return Ok(None),
        "uniform_open" => out.push(word(field(&v, 0).trim_start_matches('b'))?),
        "sample" => return sample_args::<T>(&v, &a).map(Some),
        "mc_summary" => {
            out.extend(a.last());
            if let Some(m) = field(&v, 0).strip_prefix('g') {
                let (offset, scale) = (
                    T::from_f64(*a.get(1).ok_or("offset")?).to_f64(),
                    T::from_f64(*a.get(2).ok_or("scale")?).to_f64(),
                );
                for k in 0..parse::<u32>(m)? {
                    let x = f64::from(k + 1) * 0.618_033_988_749_894_9;
                    let w = x - Float::floor(x);
                    out.push(offset + scale * ((w * w) * w));
                }
            } else {
                out.extend(part(&a, 0, n)?);
            }
        }
        "combined_standard_uncertainty" | "combined_standard_uncertainty_covariance" => {
            return pack(&a, &[n], &[]).map(Some);
        }
        "combined_standard_uncertainty_correlated" | "effective_degrees_of_freedom" => {
            return pack(&a, &[n, n], &[]).map(Some);
        }
        "sensitivity_coefficients"
        | "mixed_derivatives"
        | "second_order_standard_uncertainty"
        | "monte_carlo_fixed"
        | "monte_carlo_adaptive" => return modeled(f, &v, n, &a),
        _ => out.extend(a),
    }
    Ok(Some(out))
}
fn modeled(f: &str, v: &[&str], n: usize, a: &[f64]) -> Result<Option<Vec<f64>>> {
    let mut out = Vec::new();
    let Some(m) = model(field(v, 0))? else {
        return Ok(None);
    };
    out.push(m);
    match f {
        "mixed_derivatives" => {
            out.push(parse(field(v, 1).trim_start_matches('i'))?);
            out.push(parse(field(v, 2).trim_start_matches('j'))?);
            out.extend_from_slice(a);
        }
        "sensitivity_coefficients" => out.extend_from_slice(a),
        "second_order_standard_uncertainty" => return pack(a, &[n], &[m]).map(Some),
        _ => {
            out.extend(a.last());
            out.push(word(field(v, 2).trim_start_matches('s'))?);
            let adaptive = f == "monte_carlo_adaptive";
            out.push(if adaptive {
                400_000.0
            } else {
                parse(field(v, 3).trim_start_matches('m'))?
            });
            if adaptive {
                out.push(parse(field(v, 3).trim_start_matches('d'))?);
            }
            out.push(length(n)?);
            let mut it = a.iter().copied();
            for name in field(v, 1).split('.') {
                out.push(f64::from(kind(name)?));
                out.extend(it.by_ref().take(2));
                out.push(if matches!(name, "triangular" | "student_t") {
                    it.next().ok_or("distribution argument")?
                } else {
                    0.0
                });
            }
        }
    }
    Ok(Some(out))
}
fn additional(name: &str, r: &[&str]) -> Result<Option<(Vec<f64>, String)>> {
    let (f, mut out) = (field(r, 0), Vec::new());
    let error;
    match name {
        "contributions" => {
            let (c, x, u) = (
                numbers(field(r, 2))?,
                numbers(field(r, 3))?,
                numbers(field(r, 4))?,
            );
            error = field(r, 6);
            if f != "relative_uncertainty_power_model" && parse::<usize>(field(r, 5))? != c.len() {
                return Ok(None);
            }
            let cuts = if f == "relative_uncertainty_power_model" {
                vec![c.len(), x.len()]
            } else {
                vec![c.len()]
            };
            let a = if cuts.len() == 2 {
                [c, x, u].concat()
            } else {
                [c, u].concat()
            };
            out = pack(&a, &cuts, &[])?;
        }
        "type_a" => {
            let x = numbers(field(r, 2))?;
            error = field(r, 4);
            if f == "type_a_evaluation" {
                out.extend(x);
            } else {
                out = pack(
                    &[x.clone(), numbers(field(r, 3))?].concat(),
                    &[x.len()],
                    &[],
                )?;
            }
        }
        "gum_validation" => {
            out = numbers(field(r, 2))?;
            error = field(r, 3);
        }
        "multivariate" => {
            let n = parse::<usize>(field(r, 1))?;
            let a = numbers(field(r, 2))?;
            out.extend(a.get(1));
            if f == "output_covariance" {
                out = pack(a.get(2..).ok_or("arguments")?, &[n], part(&a, 1, 1)?)?;
            } else {
                out.extend(a.iter().skip(2));
            }
            error = field(r, 3);
        }
        "mc_correlated" | "mc_multivariate" => return multivariate(name, r),
        _ => {
            out.push(parse(field(r, 1))?);
            if !matches!(
                f,
                "coverage_factor_arcsine"
                    | "type_b_rectangular"
                    | "type_b_triangular"
                    | "type_b_arcsine"
            ) {
                out.push(parse(field(r, 2))?);
            }
            error = field(r, 3);
        }
    }
    let error = if error != "-" && !error.contains(':') && !error.starts_with("No") {
        format!("InvalidInput:{error}")
    } else {
        error.to_string()
    };
    Ok(Some((out, error)))
}
fn multivariate(name: &str, r: &[&str]) -> Result<Option<(Vec<f64>, String)>> {
    let (f, mut out) = (field(r, 0), Vec::new());
    let error;
    if name == "mc_correlated" {
        let n = parse::<usize>(field(r, 1))?;
        let a = numbers(field(r, 2))?;
        error = field(r, 3);
        if error == "InvalidInput:work"
            || part(&a, n + n * n, n)?
                .iter()
                .any(|x| x.to_bits() != 1.0_f64.to_bits())
        {
            return Ok(None);
        }
        out.extend([
            0.0,
            *a.last().ok_or("p")?,
            word(
                field(r, 7)
                    .split('/')
                    .next()
                    .unwrap_or("")
                    .trim_start_matches('s'),
            )?,
            200_000.0,
        ]);
        out = pack(part(&a, 0, n + n * n)?, &[n], &out)?;
    } else {
        let m = parse::<usize>(field(r, 1))?;
        let v = numbers(field(r, 2))?;
        let (e, c) = (numbers(field(r, 3))?, numbers(field(r, 4))?);
        error = field(r, 7);
        if matches!(error, "InvalidInput:estimate" | "InvalidInput:covariance")
            && f == "mc_multivariate_summary"
            || error == "InvalidInput:work"
        {
            return Ok(None);
        }
        out.push(length(m)?);
        if f == "mc_coverage_region_factor" {
            out.push(parse(field(r, 5))?);
            out = pack(&[e.clone(), c.clone()].concat(), &[e.len(), c.len()], &out)?;
        }
        out.extend(v);
    }
    Ok(Some((out, error.to_string())))
}
fn hex(a: &[f64]) -> String {
    if a.is_empty() {
        "-".into()
    } else {
        a.iter()
            .map(|x| format!("{:016x}", x.to_bits()))
            .collect::<Vec<_>>()
            .join(",")
    }
}
fn record<T: Float>(
    w: &mut impl Write,
    r: &[&str],
    id: &str,
    a: &[f64],
    error: &str,
) -> Result<()> {
    let f = field(r, 0);
    let number = FUNCTION_NAMES
        .iter()
        .position(|name| name.to_str() == Ok(f))
        .ok_or("missing numbered function")?;
    let mut out = Vec::new();
    let (status, detail, got) = match call::<T>(u32::try_from(number)?, a, &mut out) {
        Ok(()) => (0, String::new(), "-".to_string()),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let bytes: Vec<_> = d
                .field
                .iter()
                .map(|c| c.to_ne_bytes()[0])
                .take_while(|c| *c != 0)
                .collect();
            let name = String::from_utf8(bytes)?;
            let got = match d.code & 255 {
                1 => format!("InvalidInput:{name}"),
                2 => "NoValue".into(),
                3 => "NoConvergence".into(),
                _ => return Err("unexpected status".into()),
            };
            (d.code, name, got)
        }
        Err(e) => return Err(format!("{id}: {e:?}").into()),
    };
    if got != error {
        return Err(format!("{id}: expected {error}, got {got}").into());
    }
    Ok(writeln!(
        w,
        "R\tf{}\t{number}\t{id}\t{}\t{}\t{status}\t{}",
        if T::MANTISSA_DIGITS == 53 { 64 } else { 32 },
        hex(a),
        hex(&out),
        if detail.is_empty() { "-" } else { &detail }
    )?)
}
fn replay<T: Float>(w: &mut impl Write, name: &str, text: &str) -> Result<(usize, usize)> {
    let (mut rows, mut native) = (0, 0);
    for (line, s) in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
        .enumerate()
    {
        let columns: Vec<_> = s.split('\t').collect();
        if field(&columns, 0) == "function" {
            continue;
        }
        for case in 0..field(&columns, 1).split('|').count() {
            let r: Vec<_> = columns
                .iter()
                .map(|v| v.split('|').nth(case).unwrap_or(v))
                .collect();
            let args = if name == "values" {
                original::<T>(&r)?.map(|a| (a, field(&r, 4).to_string()))
            } else {
                additional(name, &r)?
            };
            if let Some((a, error)) = args {
                record::<T>(w, &r, &format!("{name}:{line}:{case}"), &a, &error)?;
                rows += 1;
                if name == "mc_multivariate"
                    && field(&r, 0) == "mc_multivariate_summary"
                    && error == "-"
                {
                    for p in field(&r, 5).split(',') {
                        let region: Vec<_> = r
                            .iter()
                            .enumerate()
                            .map(|(i, v)| {
                                if i == 0 {
                                    "mc_coverage_region_factor"
                                } else if i == 5 {
                                    p
                                } else {
                                    v
                                }
                            })
                            .collect();
                        let (args, expected) =
                            additional(name, &region)?.ok_or("region fixture")?;
                        record::<T>(
                            w,
                            &region,
                            &format!("{name}:{line}:{case}:p{p}"),
                            &args,
                            &expected,
                        )?;
                        rows += 1;
                    }
                }
            } else {
                native += 1;
            }
        }
    }
    Ok((rows, native))
}
fn main() -> Result<()> {
    let mut w = io::BufWriter::new(io::stdout().lock());
    let (mut rows, mut native) = (0, 0);
    macro_rules! tables {
        ($($name:literal => $folder:literal),+ $(,)?) => { $(
            let a = replay::<f64>(&mut w, $name, include_str!(concat!("../../tests/", $folder, "/", $name, ".tsv")))?;
            let b = replay::<f32>(&mut w, $name, include_str!(concat!("../../tests/", $folder, "/", $name, "_f32.tsv")))?;
            let excluded = match $name { "values" => 505, "contributions" => 6, "mc_correlated" => 9, "mc_multivariate" => 3, _ => 0 };
            if a.1 != excluded || b.1 != excluded { return Err(format!("{}: native-only count {:?}/{:?}", $name, a, b).into()); }
            rows += a.0+b.0; native += a.1+b.1;
        )+ };
    }
    tables!("values" => "fixtures", "contributions" => "data", "coverage_region" => "data", "coverage_shapes" => "data", "gum_validation" => "data", "mc_correlated" => "data", "mc_multivariate" => "data", "multivariate" => "data", "type_a" => "data", "type_b" => "data");
    // Native-only: model_value, splitmix64, models absent from Builtin, explicit short buffers.
    if native != 1046 {
        return Err(format!("native-only count {native}, expected 1046").into());
    }
    Ok(writeln!(w, "END {rows}")?)
}
