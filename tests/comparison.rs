//! Comparison scores and consensus replays (route O from `tests/data/comparison.tsv`), the hand
//! cases of the task text (route X), and the defining equations and properties (route P).
#![cfg(test)]
use ricemath_gum::comparison::{
    ScoreClass, ScoreKind, consensus_dersimonian_laird, consensus_mandel_paule,
    consistency_chi_square, degree_of_equivalence, degree_of_equivalence_to_weighted_mean,
    en_number, pairwise_degree_of_equivalence, score_class, z_prime_score, z_score, zeta_score,
};
use ricemath_gum::{Error, Float};

const DATA: &str = include_str!("data/comparison.tsv");

fn cnt(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap())
}

fn numbers(s: &str) -> Vec<f64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
}

fn close(got: f64, want: f64, rel: f64, line: &str) {
    assert!(
        (got - want).abs() <= rel * want.abs() + 1e-300,
        "{line}: {got} != {want}"
    );
}

fn run(f: &str, variant: &str, p: &[f64], q: &[f64], i: usize) -> Result<Vec<f64>, Error> {
    let v = |x: Result<f64, Error>| x.map(|a| vec![a]);
    let t = |x: Result<(f64, f64, f64), Error>| x.map(|(a, b, c)| vec![a, b, c]);
    match f {
        "en_number" => v(en_number(p[0], p[1], p[2], p[3])),
        "zeta_score" => v(zeta_score(p[0], p[1], p[2], p[3])),
        "z_score" => v(z_score(p[0], p[1], p[2])),
        "z_prime_score" => v(z_prime_score(p[0], p[1], p[2], p[3])),
        "degree_of_equivalence" => t(degree_of_equivalence(p[0], p[1], p[2], p[3], p[4])),
        "pairwise_degree_of_equivalence" => {
            t(pairwise_degree_of_equivalence(p[0], p[1], p[2], p[3]))
        }
        "degree_of_equivalence_to_weighted_mean" => {
            t(degree_of_equivalence_to_weighted_mean(p, q, i))
        }
        "score_class" => {
            let kind = match variant {
                "En" => ScoreKind::En,
                "Zeta" => ScoreKind::Zeta,
                "Z" => ScoreKind::Z,
                _ => ScoreKind::ZPrime,
            };
            score_class(p[0], kind).map(|c| vec![f64::from(c as u8)])
        }
        "consistency_chi_square" => {
            consistency_chi_square(p, q).map(|(c, d, pv)| vec![c, cnt(d), pv])
        }
        "consensus_dersimonian_laird" => t(consensus_dersimonian_laird(p, q)),
        "consensus_mandel_paule" => t(consensus_mandel_paule(p, q)),
        _ => panic!("unknown function {f}"),
    }
}

fn error_matches(e: &Error, want: &str) -> bool {
    match e {
        Error::InvalidInput { name, .. } => want == format!("InvalidInput:{name}"),
        Error::NoValue { .. } => want == "NoValue",
        _ => false,
    }
}

#[test]
fn replay_f64() {
    let (mut ok, mut errs) = (0, 0);
    for line in DATA.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let (p, q) = (numbers(f[2]), numbers(f[3]));
        let result = run(f[0], f[1], &p, &q, f[4].parse().unwrap());
        if f[5] == "-" {
            let got = result.unwrap_or_else(|e| panic!("{line}: {e}"));
            let want = numbers(f[6]);
            assert_eq!(got.len(), want.len(), "{line}");
            for (g, w) in got.iter().zip(&want) {
                // tau2 = 0 and the degrees of freedom are exact
                if *w == 0.0 {
                    assert!(g.abs() <= 1e-14, "{line}: {g}");
                } else if f[0] == "consistency_chi_square" && *g < 1e-30 {
                    assert!(*w < 1e-29, "{line}");
                } else {
                    close(*g, *w, 1e-12, line);
                }
            }
            ok += 1;
        } else {
            let e = result.expect_err(line);
            assert!(error_matches(&e, f[5]), "{line}: {e}");
            errs += 1;
        }
    }
    assert!(ok > 400 && errs >= 24, "{ok} {errs}");
}

#[test]
fn replay_f32_scores() {
    for line in DATA.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        if f[5] != "-" || !["en_number", "zeta_score"].contains(&f[0]) {
            continue;
        }
        let p: Vec<f32> = numbers(f[2]).iter().map(|v| f32::from_f64(*v)).collect();
        let got = if f[0] == "en_number" {
            en_number(p[0], p[1], p[2], p[3])
        } else {
            zeta_score(p[0], p[1], p[2], p[3])
        }
        .unwrap();
        close(f64::from(got), numbers(f[6])[0], 1e-4, line);
    }
}

#[test]
fn hand_cases() {
    let en = en_number(10.3_f64, 0.2, 10.0, 0.1).unwrap();
    close(en, 1.341_640_786_499_873_8, 1e-14, "en");
    let (m, u, t) = consensus_dersimonian_laird(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap();
    close(m, 11.0, 1e-14, "m");
    close(u, 0.577_350_269_189_625_8, 1e-14, "u");
    close(t, 0.75, 1e-14, "t");
    let (x, s) = ([10.0_f64, 12.0, 11.0, 13.0], [0.5, 1.0, 0.5, 2.0]);
    let (m, u, t) = consensus_dersimonian_laird(&x, &s).unwrap();
    close(t, 43.0 / 105.0, 1e-13, "dl tau2");
    close(m, 10.910_998_705_116_393, 1e-13, "dl mean");
    close(u, 0.501_965_763_984_582_8, 1e-13, "dl u");
    let (m, u, t) = consensus_mandel_paule(&x, &s).unwrap();
    close(t, 0.447_974_935_933_616_76, 1e-12, "mp tau2");
    close(m, 10.922_649_172_990_731, 1e-12, "mp mean");
    close(u, 0.514_285_081_217_520_9, 1e-12, "mp u");
}

fn series(n: usize, seed: u64) -> (Vec<f64>, Vec<f64>) {
    let mut s = seed;
    let mut next = || {
        s = s.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        f64::from(u32::try_from(s >> 33).unwrap()) / f64::from(1_u32 << 31)
    };
    let u: Vec<f64> = (0..n).map(|_| 0.2 + next()).collect();
    let x: Vec<f64> = u.iter().map(|ui| (next() - 0.5) * 6.0 * ui).collect();
    (x, u)
}

#[test]
fn defining_equations() {
    for n in 2..30 {
        let (x, u) = series(n, n as u64);
        let (_, _, tau2) = consensus_mandel_paule(&x, &u).unwrap();
        if tau2 > 0.0 {
            let w: Vec<f64> = u.iter().map(|a| 1.0 / (a * a + tau2)).collect();
            let m = w.iter().zip(&x).map(|(a, b)| a * b).sum::<f64>() / w.iter().sum::<f64>();
            let f: f64 = w
                .iter()
                .zip(&x)
                .map(|(a, b)| a * (b - m) * (b - m))
                .sum::<f64>()
                - (cnt(n) - 1.0);
            assert!(f.abs() < 1e-10 * (cnt(n) - 1.0), "n {n}: F {f}");
        }
        let (_, _, tau2) = consensus_dersimonian_laird(&x, &u).unwrap();
        if tau2 > 0.0 {
            let (q, dof, _) = consistency_chi_square(&x, &u).unwrap();
            let w: Vec<f64> = u.iter().map(|a| 1.0 / (a * a)).collect();
            let s1: f64 = w.iter().sum();
            let s2: f64 = w.iter().map(|a| a * a).sum();
            let rhs = cnt(dof) + tau2 * (s1 - s2 / s1);
            assert!((q - rhs).abs() < 1e-12 * q, "n {n}");
        }
    }
}

#[test]
fn equal_uncertainties_agree_and_consistent_data_gives_zero() {
    let x = [1.0_f64, 4.0, 2.0, 9.0, 3.0];
    let (_, _, a) = consensus_dersimonian_laird(&x, &[0.7; 5]).unwrap();
    let (_, _, b) = consensus_mandel_paule(&x, &[0.7; 5]).unwrap();
    close(a, b, 1e-12, "tau2 equal u");
    let (_, _, a) = consensus_dersimonian_laird(&[1.0_f64, 1.001, 0.999], &[1.0; 3]).unwrap();
    let (_, _, b) = consensus_mandel_paule(&[1.0_f64, 1.001, 0.999], &[1.0; 3]).unwrap();
    assert_eq!((a.to_bits(), b.to_bits()), (0, 0));
}

#[test]
fn classes_and_properties() {
    assert_eq!(
        score_class(1.0_f64, ScoreKind::En),
        Ok(ScoreClass::Satisfactory)
    );
    assert_eq!(
        score_class(-1.1_f64, ScoreKind::En),
        Ok(ScoreClass::Unsatisfactory)
    );
    assert_eq!(
        score_class(-2.0_f64, ScoreKind::Z),
        Ok(ScoreClass::Satisfactory)
    );
    assert_eq!(
        score_class(2.5_f64, ScoreKind::ZPrime),
        Ok(ScoreClass::Questionable)
    );
    assert_eq!(
        score_class(3.5_f64, ScoreKind::Zeta),
        Ok(ScoreClass::Unsatisfactory)
    );
    assert!(score_class(f64::NAN, ScoreKind::Zeta).is_err());
    assert_eq!(en_number(2.0_f64, 1.0, 2.0, 1.0), Ok(0.0));
    let a = en_number(3.0_f64, 0.5, 1.0, 0.25).unwrap();
    let b = en_number(1.0_f64, 0.25, 3.0, 0.5).unwrap();
    assert_eq!(a.to_bits(), (-b).to_bits());
    // no overflow of the root
    assert!(en_number(1e300_f64, 1e200, 0.0, 1e200).is_ok());
    // the weighted-mean degree of equivalence equals the pairwise form with the covariance u_ref^2
    let (x, u) = ([10.0_f64, 12.0, 11.0], [0.5, 0.6, 0.7]);
    let (d, ud, _) = degree_of_equivalence_to_weighted_mean(&x, &u, 1).unwrap();
    let sw: f64 = u.iter().map(|a| 1.0 / (a * a)).sum();
    let xr = x.iter().zip(&u).map(|(a, b)| a / (b * b)).sum::<f64>() / sw;
    let (d2, ud2, _) = degree_of_equivalence(x[1], u[1], xr, (1.0 / sw).sqrt(), 1.0 / sw).unwrap();
    close(d, d2, 1e-13, "d");
    close(ud, ud2, 1e-12, "ud");
}
