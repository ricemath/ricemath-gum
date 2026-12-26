//! Checks that each job of release-ci.yml tests the unpacked crate package.

use std::fs;

fn job<'a>(workflow: &'a str, name: &str) -> &'a str {
    let Some(start) = workflow.find(&format!("\n  {name}:\n")) else {
        return "";
    };
    let rest = &workflow[start + 1..];
    // The next line with two spaces and a name starts the next job.
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i)
        .find(|&i| i > 0 && rest[i + 3..].starts_with(|c: char| c.is_ascii_lowercase()))
        .unwrap_or(rest.len());
    &rest[..end]
}

fn workflow() -> String {
    let path = format!(
        "{}/../.github/workflows/release-ci.yml",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_to_string(path).unwrap_or_default()
}

#[test]
fn each_job_tests_the_unpacked_package() {
    // Given release-ci.yml, when each job is read, then it packages, unpacks and tests from the unpacked folder.
    let w = workflow();
    assert!(!w.is_empty(), "release-ci.yml not read");
    for name in ["native", "musl", "emulated"] {
        let j = job(&w, name);
        assert!(
            j.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}: no package step"
        );
        assert!(j.contains("tar -xzf"), "{name}: no unpack");
        assert!(j.contains("package-test"), "{name}: no test target folder");
        assert!(
            j.contains("${LIB_CRATE}-*"),
            "{name}: crate name not from LIB_CRATE"
        );
    }
    assert!(
        job(&w, "emulated").contains("cross test --release --target"),
        "emulated: no cross test"
    );
}

#[test]
fn native_and_alpine_check_for_exactly_one_crate_file() {
    // Given release-ci.yml, when the native and Alpine jobs are read, then each checks for one .crate file.
    let w = workflow();
    for name in ["native", "musl"] {
        assert!(
            job(&w, name).contains("expected exactly one .crate file"),
            "{name}: no single-file check"
        );
    }
}

#[test]
fn windows_path_goes_through_cygpath() {
    // Given release-ci.yml, when the native job is read, then the Windows path is converted by cygpath.
    let w = workflow();
    assert!(job(&w, "native").contains("cygpath -u"), "no cygpath");
}
