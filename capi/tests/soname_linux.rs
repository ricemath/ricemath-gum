//! Checks on Linux that the shared library has a SONAME and that a program linked
//! with the full path of the file records only the short name.

#![cfg(target_os = "linux")]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SHORT_NAME: &str = "libricemath_gum_capi.so";

/// The target folder that holds this test binary: target/<profile>/deps/<test> -> target/<profile>.
fn profile_dir() -> PathBuf {
    let exe = std::env::current_exe().expect("test binary path");
    exe.parent()
        .and_then(|deps| deps.parent())
        .expect("target profile folder")
        .to_path_buf()
}

fn shared_library() -> PathBuf {
    let path = profile_dir().join(SHORT_NAME);
    assert!(path.is_file(), "shared library not built: {}", path.display());
    path
}

/// Runs readelf -d and returns its output.
fn dynamic_section(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("readelf runs");
    assert!(out.status.success(), "readelf failed on {}", path.display());
    String::from_utf8(out.stdout).expect("readelf output is UTF-8")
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
fn shared_library_has_soname_short_name() {
    let section = dynamic_section(&shared_library());
    let sonames = bracketed(&section, "Library soname");
    assert_eq!(sonames, vec![SHORT_NAME.to_string()], "readelf -d:\n{section}");
}

#[test]
fn program_linked_by_full_path_needs_only_short_name() {
    let lib = shared_library();
    let dir = profile_dir().join("soname-test");
    fs::create_dir_all(&dir).expect("scratch folder");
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
        .expect("cc runs");
    assert!(status.success(), "linking with the full path failed");

    let section = dynamic_section(&program);
    let needed = bracketed(&section, "Shared library");
    assert!(
        needed.iter().any(|name| name == SHORT_NAME),
        "NEEDED lacks {SHORT_NAME}: {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED holds a path: {needed:?}"
    );
}
