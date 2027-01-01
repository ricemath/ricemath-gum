//! Tests of `tools/lint/check_fn_docs.py`, the gate check of the rustdoc sections.

#![cfg(test)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{fs, io};

const FULL: &str = "/// F.\n///\n/// # Usage\n///\n/// # Examples\n///\n/// # See also\n";

/// Standalone packages may omit Python; repository checks must have it.
fn no_python() -> bool {
    if !Path::new(env!("CARGO_MANIFEST_DIR")).join("tools").is_dir() {
        eprintln!("SKIP: tools is absent from the crate package");
        return true;
    }
    if !Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
    {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "MISSING TOOL: python3"
        );
        eprintln!("Standalone package: Python checks are unavailable");
        return true;
    }
    false
}

/// Runs the check on the crate at `root`.
fn check(root: &Path) -> io::Result<Output> {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint/check_fn_docs.py");
    Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(root)
        .output()
}

/// Makes a scratch crate whose `src/sub/a.rs` holds `source`, and runs the check on it.
fn check_source(name: &str, source: &str) -> io::Result<Output> {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("check_fn_docs")
        .join(name);
    fs::create_dir_all(root.join("src/sub"))?;
    fs::write(root.join("src/sub/a.rs"), source)?;
    check(&root)
}

#[test]
fn passes_on_the_crate() -> io::Result<()> {
    if no_python() {
        return Ok(());
    }
    let out = check(Path::new(env!("CARGO_MANIFEST_DIR")))?;
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    Ok(())
}

#[test]
fn fails_with_file_line_and_missing_sections() -> io::Result<()> {
    if no_python() {
        return Ok(());
    }
    let out = check_source("bare", "//! M.\n\n/// F.\npub fn bare() {}\n")?;
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("src/sub/a.rs:4: pub fn bare lacks # Usage, # Examples, # See also\n"),
        "{err}"
    );
    Ok(())
}

#[test]
fn requires_errors_only_for_a_result() -> io::Result<()> {
    if no_python() {
        return Ok(());
    }
    let signature = "#[must_use]\npub const fn f(\n    x: [u8; 2],\n) -> Result<u8, ()> {\n";
    let out = check_source("result", &format!("{FULL}{signature}}}\n"))?;
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("pub fn f lacks # Errors\n"), "{err}");

    let documented = format!("{FULL}///\n/// # Errors\n{signature}}}\n");
    assert!(check_source("result_ok", &documented)?.status.success());

    // A `Result` in an argument is not a returned `Result`; a private function is not checked.
    let argument =
        format!("{FULL}pub fn g(f: fn() -> Result<(), ()>) {{}}\npub(crate) fn h() {{}}\n");
    assert!(check_source("argument", &argument)?.status.success());
    Ok(())
}

#[test]
fn ignores_a_heading_in_a_code_fence() -> io::Result<()> {
    if no_python() {
        return Ok(());
    }
    let source = "/// # Usage\n/// # Examples\n/// ```\n/// # See also\n/// ```\npub fn f() {}\n";
    let out = check_source("fence", source)?;
    assert_eq!(out.status.code(), Some(1));
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("pub fn f lacks # See also\n"), "{err}");
    Ok(())
}

#[test]
fn fails_when_it_finds_no_function() -> io::Result<()> {
    if no_python() {
        return Ok(());
    }
    assert_eq!(check_source("empty", "//! M.\n")?.status.code(), Some(1));
    Ok(())
}

#[test]
fn generated_forms_inherit_docs_but_handwritten_forms_need_sections() -> io::Result<()> {
    if no_python() {
        return Ok(());
    }
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join("check_fn_docs")
        .join("generated_forms");
    fs::create_dir_all(root.join("src/generated"))?;
    fs::write(
        root.join("src/plain.rs"),
        format!("{FULL}pub fn plain() {{}}\n"),
    )?;
    fs::write(
        root.join("src/generated/plain.rs"),
        "pub fn plain_ratio() {}\n",
    )?;
    assert!(check(&root)?.status.success());
    fs::write(root.join("src/plain.rs"), "pub fn hand_ratio() {}\n")?;
    let out = check(&root)?;
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("hand_ratio lacks # Usage"));
    Ok(())
}
