//! Native bits for fixture calls expressible by the numbered WebAssembly ABI.
use core::str::FromStr;
use ricemath_gum::{Float, RandomSource, sample};
use ricemath_gum_capi::{RmGumDistribution, distribution_of};
use ricemath_gum_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

fn parse<T: FromStr>(s: &str) -> io::Result<T> {
    s.parse()
        .map_err(|_| io::Error::other(format!("bad fixture number: {s}")))
}
fn field<'a>(r: &[&'a str], i: usize) -> io::Result<&'a str> {
    r.get(i)
        .copied()
        .ok_or_else(|| io::Error::other("missing fixture column"))
}
fn numbers(s: &str) -> io::Result<Vec<f64>> {
    s.split(',').filter(|v| *v != "-").map(parse).collect()
}
fn length(n: usize) -> io::Result<f64> {
    Ok(f64::from(u32::try_from(n).map_err(io::Error::other)?))
}
fn counted(out: &mut Vec<f64>, values: &[f64]) -> io::Result<()> {
    out.push(length(values.len())?);
    out.extend_from_slice(values);
    Ok(())
}
fn part(a: &[f64], start: usize, n: usize) -> io::Result<&[f64]> {
    a.get(start..start + n)
        .ok_or_else(|| io::Error::other("short fixture arguments"))
}
fn word(s: &str) -> io::Result<f64> {
    Ok(f64::from_bits(parse(s)?))
}
fn model(name: &str) -> Option<f64> {
    match name {
        "first" => Some(0.0),
        "product2" => Some(1.0),
        "square" => Some(2.0),
        _ => None,
    }
}
fn kind(name: &str) -> io::Result<i32> {
    match name {
        "normal" => Ok(0),
        "rectangular" => Ok(1),
        "triangular" => Ok(2),
        "arcsine" => Ok(3),
        "student_t" => Ok(4),
        _ => Err(io::Error::other("unknown distribution")),
    }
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
fn sample_args<T: Float>(v: &[&str], a: &[f64]) -> io::Result<Vec<f64>> {
    let name = field(v, 0)?;
    let k = kind(name)?;
    let mut params = a.to_vec();
    params.resize(3, 0.0);
    let mut rng = Random(parse(field(v, 2)?.trim_start_matches('s'))?);
    let d = distribution_of(&RmGumDistribution {
        kind: k,
        a: T::from_f64(*params.first().ok_or_else(|| io::Error::other("a"))?),
        b: T::from_f64(*params.get(1).ok_or_else(|| io::Error::other("b"))?),
        c: T::from_f64(*params.get(2).ok_or_else(|| io::Error::other("c"))?),
    });
    for _ in 0..parse::<usize>(field(v, 3)?.trim_start_matches('i'))? {
        sample(&d.map_err(io::Error::other)?, &mut rng).map_err(io::Error::other)?;
    }
    let mut out = vec![f64::from(k)];
    out.extend(params);
    out.push(f64::from_bits(rng.0));
    Ok(out)
}
fn original<T: Float>(r: &[&str]) -> io::Result<Option<Vec<f64>>> {
    let (f, v, n, a) = (
        field(r, 0)?,
        field(r, 1)?.split('/').collect::<Vec<_>>(),
        parse::<usize>(field(r, 2)?.replace('-', "0").as_str())?,
        numbers(field(r, 3)?)?,
    );
    let mut out = Vec::new();
    match f {
        "model_value" | "splitmix64" => return Ok(None),
        "uniform_open" => out.push(word(field(&v, 0)?.trim_start_matches('b'))?),
        "sample" => return sample_args::<T>(&v, &a).map(Some),
        "mc_summary" => {
            out.extend(a.last());
            if let Some(m) = field(&v, 0)?.strip_prefix('g') {
                let (offset, scale) = (
                    T::from_f64(*a.get(1).ok_or_else(|| io::Error::other("offset"))?).to_f64(),
                    T::from_f64(*a.get(2).ok_or_else(|| io::Error::other("scale"))?).to_f64(),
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
        "combined_standard_uncertainty"
        | "combined_standard_uncertainty_covariance"
        | "combined_standard_uncertainty_correlated"
        | "effective_degrees_of_freedom" => {
            counted(&mut out, part(&a, 0, n)?)?;
            if matches!(
                f,
                "combined_standard_uncertainty_correlated" | "effective_degrees_of_freedom"
            ) {
                counted(&mut out, part(&a, n, n)?)?;
                out.extend(a.iter().skip(2 * n));
            } else {
                out.extend(a.iter().skip(n));
            }
        }
        "sensitivity_coefficients"
        | "mixed_derivatives"
        | "second_order_standard_uncertainty"
        | "uncertainty_budget"
        | "monte_carlo_fixed"
        | "monte_carlo_adaptive" => {
            let Some(m) = model(field(&v, 0)?) else {
                return Ok(None);
            };
            out.push(m);
            match f {
                "mixed_derivatives" => {
                    out.push(parse(field(&v, 1)?.trim_start_matches('i'))?);
                    out.push(parse(field(&v, 2)?.trim_start_matches('j'))?);
                    out.extend(a);
                }
                "sensitivity_coefficients" => out.extend(a),
                "second_order_standard_uncertainty" => {
                    counted(&mut out, part(&a, 0, n)?)?;
                    out.extend(a.iter().skip(n));
                }
                "uncertainty_budget" => {
                    out.extend(a.last());
                    for start in [0, n, 2 * n] {
                        counted(&mut out, part(&a, start, n)?)?;
                    }
                    out.extend(a.iter().skip(3 * n).take(a.len().saturating_sub(3 * n + 1)));
                }
                _ => {
                    out.extend(a.last());
                    out.push(word(field(&v, 2)?.trim_start_matches('s'))?);
                    let adaptive = f == "monte_carlo_adaptive";
                    out.push(if adaptive {
                        400_000.0
                    } else {
                        parse(field(&v, 3)?.trim_start_matches('m'))?
                    });
                    if adaptive {
                        out.push(parse(field(&v, 3)?.trim_start_matches('d'))?);
                    }
                    out.push(length(n)?);
                    let mut it = a.iter().copied();
                    for name in field(&v, 1)?.split('.') {
                        out.push(f64::from(kind(name)?));
                        out.extend(it.by_ref().take(2));
                        out.push(if matches!(name, "triangular" | "student_t") {
                            it.next()
                                .ok_or_else(|| io::Error::other("distribution argument"))?
                        } else {
                            0.0
                        });
                    }
                }
            }
        }
        _ => out.extend(a),
    }
    Ok(Some(out))
}
fn additional(name: &str, r: &[&str]) -> io::Result<Option<(Vec<f64>, String)>> {
    let (f, mut out) = (field(r, 0)?, Vec::new());
    let error;
    match name {
        "contributions" => {
            let (c, x, u) = (
                numbers(field(r, 2)?)?,
                numbers(field(r, 3)?)?,
                numbers(field(r, 4)?)?,
            );
            error = field(r, 6)?;
            if f != "relative_uncertainty_power_model" && parse::<usize>(field(r, 5)?)? != c.len() {
                return Ok(None);
            }
            counted(&mut out, &c)?;
            if f == "relative_uncertainty_power_model" {
                counted(&mut out, &x)?;
            }
            out.extend(u);
        }
        "type_a" => {
            let x = numbers(field(r, 2)?)?;
            error = field(r, 4)?;
            if f == "type_a_evaluation" {
                out.extend(x);
            } else {
                counted(&mut out, &x)?;
                out.extend(numbers(field(r, 3)?)?);
            }
        }
        "gum_validation" => {
            out = numbers(field(r, 2)?)?;
            error = field(r, 3)?;
        }
        "multivariate" => {
            let n = parse::<usize>(field(r, 1)?)?;
            let a = numbers(field(r, 2)?)?;
            out.extend(a.get(1));
            if f == "output_covariance" {
                counted(&mut out, part(&a, 2, n)?)?;
                out.extend(a.iter().skip(2 + n));
            } else {
                out.extend(a.iter().skip(2));
            }
            error = field(r, 3)?;
        }
        "mc_correlated" => {
            let n = parse::<usize>(field(r, 1)?)?;
            let a = numbers(field(r, 2)?)?;
            error = field(r, 3)?;
            if error == "InvalidInput:work"
                || part(&a, n + n * n, n)?
                    .iter()
                    .any(|x| x.to_bits() != 1.0_f64.to_bits())
            {
                return Ok(None);
            }
            out.extend([
                0.0,
                *a.last().ok_or_else(|| io::Error::other("p"))?,
                word(
                    field(r, 7)?
                        .split('/')
                        .next()
                        .unwrap_or("")
                        .trim_start_matches('s'),
                )?,
                200_000.0,
            ]);
            counted(&mut out, part(&a, 0, n)?)?;
            out.extend(part(&a, n, n * n)?);
        }
        "mc_multivariate" => {
            let m = parse::<usize>(field(r, 1)?)?;
            let v = numbers(field(r, 2)?)?;
            let (e, c) = (numbers(field(r, 3)?)?, numbers(field(r, 4)?)?);
            error = field(r, 7)?;
            if (f == "mc_multivariate_summary" && (e.len() != m || c.len() != m * m))
                || error == "InvalidInput:work"
            {
                return Ok(None);
            }
            out.push(length(m)?);
            if f == "mc_coverage_region_factor" {
                out.push(parse(field(r, 5)?)?);
                counted(&mut out, &e)?;
                counted(&mut out, &c)?;
            }
            out.extend(v);
        }
        _ => {
            out.push(parse(field(r, 1)?)?);
            if !matches!(
                f,
                "coverage_factor_arcsine"
                    | "type_b_rectangular"
                    | "type_b_triangular"
                    | "type_b_arcsine"
            ) {
                out.push(parse(field(r, 2)?)?);
            }
            error = field(r, 3)?;
        }
    }
    let error = if error != "-" && !error.contains(':') && !error.starts_with("No") {
        format!("InvalidInput:{error}")
    } else {
        error.to_string()
    };
    Ok(Some((out, error)))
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
) -> io::Result<()> {
    let f = field(r, 0)?;
    let number = FUNCTION_NAMES
        .iter()
        .position(|name| name.to_str() == Ok(f))
        .ok_or_else(|| io::Error::other("missing numbered function"))?;
    let mut out = Vec::new();
    let (status, detail, got) = match call::<T>(
        u32::try_from(number).map_err(io::Error::other)?,
        a,
        &mut out,
    ) {
        Ok(()) => (0, String::new(), "-".to_string()),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let bytes: Vec<_> = d
                .field
                .iter()
                .map(|c| c.to_ne_bytes()[0])
                .take_while(|c| *c != 0)
                .collect();
            let name = String::from_utf8(bytes).map_err(io::Error::other)?;
            let got = match d.code & 255 {
                1 => format!("InvalidInput:{name}"),
                2 => "NoValue".into(),
                3 => "NoConvergence".into(),
                _ => return Err(io::Error::other("unexpected status")),
            };
            (d.code, name, got)
        }
        Err(e) => return Err(io::Error::other(format!("{id}: {e:?}"))),
    };
    if got != error {
        return Err(io::Error::other(format!(
            "{id}: expected {error}, got {got}"
        )));
    }
    writeln!(
        w,
        "R\tf{}\t{number}\t{id}\t{}\t{}\t{status}\t{}",
        if T::MANTISSA_DIGITS == 53 { 64 } else { 32 },
        hex(a),
        hex(&out),
        if detail.is_empty() { "-" } else { &detail }
    )
}
fn replay<T: Float>(w: &mut impl Write, name: &str, text: &str) -> io::Result<(usize, usize)> {
    let (mut rows, mut native) = (0, 0);
    for (line, s) in text
        .lines()
        .filter(|s| !s.starts_with('#') && !s.is_empty())
        .enumerate()
    {
        let columns: Vec<_> = s.split('\t').collect();
        if field(&columns, 0)? == "function" {
            continue;
        }
        for case in 0..field(&columns, 1)?.split('|').count() {
            let r: Vec<_> = columns
                .iter()
                .map(|v| v.split('|').nth(case).unwrap_or(v))
                .collect();
            let args = if name == "values" {
                original::<T>(&r)?.map(|a| (a, field(&r, 4).unwrap_or("").to_string()))
            } else {
                additional(name, &r)?
            };
            if let Some((a, error)) = args {
                record::<T>(w, &r, &format!("{name}:{line}:{case}"), &a, &error)?;
                rows += 1;
            } else {
                native += 1;
            }
        }
    }
    Ok((rows, native))
}
fn main() -> io::Result<()> {
    let mut w = io::BufWriter::new(io::stdout().lock());
    let (mut rows, mut native) = (0, 0);
    macro_rules! tables {
        ($($name:literal => $folder:literal),+ $(,)?) => { $(
            let a = replay::<f64>(&mut w, $name, include_str!(concat!("../../tests/", $folder, "/", $name, ".tsv")))?;
            let b = replay::<f32>(&mut w, $name, include_str!(concat!("../../tests/", $folder, "/", $name, "_f32.tsv")))?;
            rows += a.0+b.0; native += a.1+b.1;
        )+ };
    }
    tables!("values" => "fixtures", "contributions" => "data", "coverage_region" => "data", "coverage_shapes" => "data", "gum_validation" => "data", "mc_correlated" => "data", "mc_multivariate" => "data", "multivariate" => "data", "type_a" => "data", "type_b" => "data");
    // Native-only: model_value, splitmix64, models absent from Builtin, explicit short buffers.
    if native == 0 {
        return Err(io::Error::other("native-only count missing"));
    }
    writeln!(w, "END {rows}")
}
