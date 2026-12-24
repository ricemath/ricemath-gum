//! Checks the release workflow file and its section in the C document.

use std::fs;

fn root(path: &str) -> String {
    let full = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), path);
    fs::read_to_string(&full).unwrap_or_default()
}

const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn check_workflow(w: &str) -> Result<(), String> {
    for t in ["'v*'", "'c-v*'", "workflow_dispatch:"] {
        if !w.contains(t) {
            return Err(format!("missing trigger {t}"));
        }
    }
    let mut uses = 0;
    for line in w.lines() {
        let l = line.trim_start().trim_start_matches("- ");
        if let Some(rest) = l.strip_prefix("uses:") {
            uses += 1;
            let r = rest.trim();
            let sha = r.split('@').nth(1).unwrap_or("");
            let sha = sha.split_whitespace().next().unwrap_or("");
            if sha.len() != 40 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("unpinned action: {r}"));
            }
        }
    }
    if uses == 0 {
        return Err("no uses lines".into());
    }
    for t in TARGETS {
        if !w.contains(t) {
            return Err(format!("missing target {t}"));
        }
    }
    if !w.contains("SHA256SUMS.txt") {
        return Err("no SHA256SUMS.txt".into());
    }
    let rel = w.split("\n  release:").nth(1).ok_or("no release job")?;
    let cond = rel
        .lines()
        .find(|l| l.trim_start().starts_with("if:"))
        .ok_or("release job has no if")?;
    if !cond.contains("github.event_name == 'push'") || cond.contains("workflow_dispatch") {
        return Err("release job is not gated on push".into());
    }
    Ok(())
}

#[test]
fn workflow_is_valid() {
    let w = root(".github/workflows/c-release.yml");
    assert_eq!(check_workflow(&w), Ok(()));
}

#[test]
fn workflow_check_fails_when_release_not_gated() {
    let w = root(".github/workflows/c-release.yml").replace("github.event_name == 'push' && ", "");
    assert!(check_workflow(&w).is_err());
}

#[test]
fn workflow_check_fails_when_pin_removed() {
    let w = root(".github/workflows/c-release.yml").replacen(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
        1,
    );
    assert!(check_workflow(&w).is_err());
}

#[test]
fn docs_have_prebuilt_section() {
    let d = root("docs/c-api.md");
    assert!(d.contains("## Prebuilt archives"));
    assert!(d.contains("https://github.com/ricemath/ricemath-gum/releases"));
    assert!(d.contains("ricemath-gum-capi-<version>-<target>"));
    assert!(d.contains("sha256sum -c SHA256SUMS.txt"));
}

fn matrix_entries(w: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut target = String::new();
    for line in w.lines() {
        let l = line.trim();
        if let Some(t) = l.strip_prefix("- target: ") {
            target = t.to_string();
        } else if let Some(v) = l.strip_prefix("level: ") {
            out.push((target.clone(), v.to_string()));
        }
    }
    out
}

#[test]
fn matrix_has_ten_entries_with_levels() {
    let e = matrix_entries(&root(".github/workflows/c-release.yml"));
    assert_eq!(e.len(), 10);
    assert_eq!(e.iter().filter(|(_, l)| l == "baseline").count(), 6);
    for t in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for l in ["x86-64-v3", "x86-64-v4"] {
            assert!(e.contains(&(t.to_string(), l.to_string())), "{t} {l}");
        }
    }
    assert!(e.contains(&("aarch64-pc-windows-msvc".into(), "baseline".into())));
}

#[test]
fn level_builds_disable_fma_and_never_use_native() {
    let w = root(".github/workflows/c-release.yml");
    assert!(w.contains("-C target-cpu={0} -C target-feature=-fma"));
    assert!(!w.contains("target-cpu=native"));
    assert!(w.contains("windows-11-arm"));
    assert!(w.contains("-arch=$arch -host_arch=$arch"));
    assert!(w.contains("VC.Tools.ARM64"));
    assert!(w.contains("built and not run"));
    assert!(w.contains("python/tests/test_replay.py"));
}

#[test]
fn release_counts_ten_archives() {
    let w = root(".github/workflows/c-release.yml");
    assert!(w.contains("-eq 10"));
    assert!(!w.contains("-eq 5"));
    assert!(w.contains("archives=(*.tar.gz *.zip)"));
}

#[test]
fn docs_have_archive_table_normal_first() {
    let d = root("docs/c-api.md");
    let table = d.split("## Prebuilt archives").nth(1).unwrap_or("");
    let normal = table.find("| normal").expect("normal row");
    assert!(normal < table.find("| `x86-64-v3`").expect("v3 row"));
    assert!(table.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
