//! Scratch.
#![cfg(test)]
#[test]
fn scratch_find() {
    use std::io::Write;
    let tag = std::env::var("TAG").unwrap();
    let mut out = std::fs::File::create(format!("/tmp/s8/{tag}.txt")).unwrap();
    let mut s: u64 = 99;
    for i in 0..3_000_000u64 {
        s ^= s << 13; s ^= s >> 7; s ^= s << 17;
        let p = (s >> 11) as f64 * libm::ldexp(1.0, -53);
        let p = if i % 3 == 0 { libm::ldexp(p, -((s & 1023) as i32)) } else { p };
        if p > 0.0 && p < 1.0 {
            let a = ricemath_gum::normal_quantile(p).map(f64::to_bits);
            let b = ricemath_gum::normal_quantile(p as f32).map(f32::to_bits);
            writeln!(out, "{:e} {:?} {:e} {:?}", p, a, p as f32, b).unwrap();
        }
    }
}
