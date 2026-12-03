//! Coverage solver regressions against rounded independent oracle values.
#![cfg(test)]
mod common;

use ricemath_gum::coverage::coverage_region_factor;

#[test]
fn rounded_oracle_probe() {
    for line in include_str!("data/coverage_region.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"coverage_region_factor") || fields.get(3) != Some(&"-") {
            continue;
        }
        let p: f64 = fields[1].parse().unwrap();
        let m: u32 = fields[2].parse().unwrap();
        let oracle: f64 = fields[4].parse().unwrap();
        let actual = coverage_region_factor(p, m).unwrap();
        eprintln!("{p} {m} {} {}", actual.to_bits().abs_diff(oracle.to_bits()), actual.to_bits());
    }
}
