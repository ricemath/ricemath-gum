//! Tests of `tools/bibliography.py`: each failure of `--check` on a small sample crate.

#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{fs, io};

const SRC: &str = "pub fn f(x: f64) -> f64 {\n    x\n}\n\npub fn g(x: f64) -> f64 {\n    x\n}\n";

#[test]
fn gum_references_have_read_places_or_explicit_absence_notes() -> io::Result<()> {
    // Given the register, when GUM references are checked, then each has a page or an absence note.
    let out = Command::new("python3")
        .args([
            "-I",
            "-c",
            r"
import subprocess, sys, tomllib
def joined(name):
    return subprocess.run([sys.executable, '-I', 'tools/parts.py', '--show', name],
                          check=True, capture_output=True, text=True).stdout
funcs = tomllib.loads(joined('docs/bibliography/functions.toml'))
count = 0
for name, entry in funcs.items():
    for ref in entry.get('refs', []):
        if ref['work'] != 'jcgm100_2008':
            continue
        count += 1
        if ref['locator'] == 'missing':
            assert ref['read'] == 'none', name
            assert 'does not provide' in entry.get('note', ''), name
        else:
            assert ref['read'] == 'direct' and 'p.' in ref['locator'], name
assert count == 23
works = tomllib.loads(joined('docs/bibliography/works.toml'))
assert works['jcgm100_2008']['url'].endswith('/JCGM_100_2008_E.pdf')
provenance = joined('PROVENANCE.md')
assert 'Read directly on 2026-12-27' in provenance
assert '41bbf068fbc0d7986c98691b2d1af6680cb3044f6a1a89b3560933ed9ef9626c' in provenance
assert 'differs' in funcs['uncertainty_budget']
print('GUM citation audit: ok')
",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}
const WORKS: &str = "[w1]\nkind = \"paper\"\nauthors = [\"A, B.\"]\ntitle = \"T\"\nyear = 2000\nchecked = \"no\"\n\n[w2]\nkind = \"paper\"\nauthors = [\"C, D.\"]\ntitle = \"U\"\nyear = 2001\nchecked = \"no\"\n";
const FUNCS: &str = "[\"f\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#f\"\nrefs = [{work = \"w1\", locator = \"eq. 1\", read = \"direct\", role = \"formula\"}]\n\n[\"g\"]\nkind = \"published\"\nmethod = \"docs/methods/a.md#g\"\nrefs = [{work = \"w2\", locator = \"missing\", read = \"none\", role = \"formula\"}]\n";

/// Writes `text` to `root/rel`.
fn put(root: &Path, rel: &str, text: &str) -> io::Result<()> {
    let p = root.join(rel);
    fs::create_dir_all(p.parent().unwrap_or(root))?;
    fs::write(p, text)
}

/// Runs the tool with `arg` on `root`; returns the success flag and the output text.
fn run(root: &Path, arg: &str) -> io::Result<(bool, String)> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/bibliography.py");
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(arg)
        .arg("--root")
        .arg(root)
        .output()?;
    Ok((
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    ))
}

/// Makes the good sample, with the written files, in a folder named `name`.
fn sample(name: &str) -> io::Result<PathBuf> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("bibliography")
        .join(name);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    put(&root, "src/a.rs", SRC)?;
    put(&root, "docs/bibliography/works.toml", WORKS)?;
    put(&root, "docs/bibliography/functions.toml", FUNCS)?;
    put(&root, "docs/bibliography/first-gaps.txt", "g\n")?;
    put(&root, "docs/missing-citations.txt", "g\tno source read\n")?;
    put(
        &root,
        "docs/methods/a.md",
        "# a\n\n## f\n\nText.\n\n## g\n\nText.\n",
    )?;
    run(&root, "--write")?;
    Ok(root)
}

/// Changes one file of the sample, runs `--check`, and returns the output of a failing run.
fn broken(name: &str, rel: &str, from: &str, to: &str) -> io::Result<String> {
    let root = sample(name)?;
    let p = root.join(rel);
    let text = fs::read_to_string(&p)?;
    assert!(text.contains(from), "sample has no text {from:?} in {rel}");
    fs::write(&p, text.replace(from, to))?;
    let (ok, out) = run(&root, "--check")?;
    assert!(!ok, "check must fail for {name}: {out}");
    Ok(out)
}

#[test]
fn good_sample_passes() -> io::Result<()> {
    let root = sample("good")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(ok, "{out}");
    Ok(())
}

#[test]
fn function_with_no_entry_fails_and_is_named() -> io::Result<()> {
    let out = broken("noentry", "src/a.rs", "pub fn g(", "pub fn h(")?;
    assert!(out.contains("h: no entry"), "{out}");
    Ok(())
}

#[test]
fn incomplete_function_must_be_in_the_gap_list() -> io::Result<()> {
    let out = broken(
        "notgap",
        "docs/missing-citations.txt",
        "g\tno source read\n",
        "",
    )?;
    assert!(out.contains("g: incomplete"), "{out}");
    Ok(())
}

#[test]
fn gap_name_not_in_first_gaps_fails() -> io::Result<()> {
    let root = sample("firstgaps")?;
    put(&root, "docs/bibliography/first-gaps.txt", "\n")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(!ok && out.contains("not in first-gaps.txt"), "{out}");
    Ok(())
}

#[test]
fn complete_function_in_gap_list_fails() -> io::Result<()> {
    let root = sample("completegap")?;
    put(&root, "docs/missing-citations.txt", "g\tx\nf\tx\n")?;
    put(&root, "docs/bibliography/first-gaps.txt", "g\nf\n")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(!ok && out.contains("f: complete"), "{out}");
    Ok(())
}

#[test]
fn name_that_is_not_in_src_fails() -> io::Result<()> {
    let out = broken(
        "nosrc",
        "docs/bibliography/functions.toml",
        "[\"f\"]",
        "[\"zz\"]",
    )?;
    assert!(out.contains("zz"), "{out}");
    Ok(())
}

#[test]
fn ref_that_names_no_work_fails() -> io::Result<()> {
    let out = broken(
        "nowork",
        "docs/bibliography/functions.toml",
        "work = \"w1\"",
        "work = \"nope\"",
    )?;
    assert!(out.contains("names no work"), "{out}");
    Ok(())
}

#[test]
fn via_without_a_work_fails() -> io::Result<()> {
    let out = broken(
        "novia",
        "docs/bibliography/functions.toml",
        "read = \"direct\"",
        "read = \"via\"",
    )?;
    assert!(out.contains("via"), "{out}");
    Ok(())
}

#[test]
fn missing_heading_fails() -> io::Result<()> {
    let out = broken("noheading", "docs/methods/a.md", "## f", "## other")?;
    assert!(out.contains("heading #f is missing"), "{out}");
    Ok(())
}

#[test]
fn direct_ref_without_locator_fails() -> io::Result<()> {
    let out = broken(
        "nolocator",
        "docs/bibliography/functions.toml",
        "locator = \"eq. 1\"",
        "locator = \"missing\"",
    )?;
    assert!(out.contains("needs a locator"), "{out}");
    Ok(())
}

#[test]
fn written_file_that_differs_fails() -> io::Result<()> {
    let out = broken("differs", "src/a.rs", "# References", "# Old")?;
    assert!(out.contains("differs from what --write gives"), "{out}");
    Ok(())
}

#[test]
fn check_writes_the_files_that_are_not_in_git() -> io::Result<()> {
    let root = sample("made")?;
    let page = root.join("docs/pages/bibliography.md");
    fs::write(&page, "# Old\n")?;
    fs::remove_file(root.join("docs/bibliography/works.bib"))?;
    let (ok, out) = run(&root, "--check")?;
    assert!(ok, "{out}");
    assert!(fs::read_to_string(&page)?.starts_with("# Bibliography"));
    assert!(root.join("docs/bibliography/works.bib").is_file());
    Ok(())
}

#[test]
fn spec_citation_may_not_claim_more_than_the_register() -> io::Result<()> {
    let root = sample("spec")?;
    put(
        &root,
        "spec/a.yaml",
        "citations:\n  - source: \"U\"\n    work: w2\n    locator: \"missing\"\n    read: direct\nvalidation:\n",
    )?;
    let (ok, out) = run(&root, "--check")?;
    assert!(!ok && out.contains("says read direct"), "{out}");
    Ok(())
}

#[test]
fn withdrawn_function_needs_the_closed_entry() -> io::Result<()> {
    let root = sample("withdrawn")?;
    put(&root, "docs/withdrawn.txt", "g\tclosed\n")?;
    let (ok, out) = run(&root, "--check")?;
    assert!(!ok && out.contains("note = \"withdrawn\""), "{out}");
    Ok(())
}
