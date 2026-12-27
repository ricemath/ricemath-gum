//! Checks on Linux that the shared library has a SONAME and that a program linked
//! with the full path of the file records only the short name.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT_NAME: &str = "libricemath_gum_capi.so";

/// The target folder of the workspace, from `CARGO_TARGET_DIR` or the default `<repo>/target`.
fn target_dir() -> PathBuf {
    match std::env::var_os("CARGO_TARGET_DIR") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("target"),
    }
}

/// The debug folder, where the test profile puts the cdylib.
fn profile_dir() -> PathBuf {
    target_dir().join("debug")
}

/// Builds the cdylib of this package with the offline build and returns its path.
fn shared_library() -> Result<PathBuf, String> {
    let status = Command::new(env!("CARGO"))
        .args(["build", "--offline", "--locked", "-p", "ricemath-gum-capi"])
        .status()
        .map_err(|e| format!("cargo runs: {e}"))?;
    assert!(status.success(), "building the shared library failed");
    let path = profile_dir().join(SHORT_NAME);
    assert!(
        path.is_file(),
        "shared library not built: {}",
        path.display()
    );
    Ok(path)
}

/// Runs readelf -d and returns its output.
fn dynamic_section(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf runs: {e}"))?;
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8(out.stdout).map_err(|e| format!("readelf output is UTF-8: {e}"))
}

/// The bracketed names of the lines that match a tag, e.g. "Library soname" or "Shared library".
fn bracketed(section: &str, label: &str) -> Vec<String> {
    section
        .lines()
        .filter(|line| line.contains(label))
        .filter_map(|line| {
            let start = line.find('[')? + 1;
            let end = line[start..].find(']')? + start;
            Some(line[start..end].to_string())
        })
        .collect()
}

#[test]
fn shared_library_has_soname_short_name() -> Result<(), String> {
    let section = dynamic_section(&shared_library()?)?;
    let sonames = bracketed(&section, "Library soname");
    assert_eq!(
        sonames,
        vec![SHORT_NAME.to_string()],
        "readelf -d:\n{section}"
    );
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() -> Result<(), String> {
    let lib = shared_library()?;
    let dir = profile_dir().join("soname-test");
    fs::create_dir_all(&dir).map_err(|e| format!("scratch folder: {e}"))?;
    let program = dir.join("smoke-linked");

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic"])
        .arg("-I")
        .arg(root.join("include"))
        .arg(root.join("tests/smoke.c"))
        .arg(&lib)
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&program)
        .status()
        .map_err(|e| format!("cc runs: {e}"))?;
    assert!(status.success(), "linking with the full path failed");

    let section = dynamic_section(&program)?;
    let needed = bracketed(&section, "Shared library");
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED holds a path: {needed:?}"
    );
    Ok(())
}
