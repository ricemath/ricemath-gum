//! Checks that the emulated job of release-ci.yml uses .github/cross.toml,
//! and that s390x and powerpc64le run through the QEMU handlers of the runner.

use std::fs;

fn read(rel: &str) -> String {
    let path = format!("{}/../{rel}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Returns the text of the table `[target.<target>]` up to the next table header.
fn table<'a>(config: &'a str, target: &str) -> Option<&'a str> {
    let header = format!("[target.{target}]");
    let start = config.find(&header)? + header.len();
    let rest = &config[start..];
    let end = rest.find("\n[").map(|i| i + 1).unwrap_or(rest.len());
    Some(&rest[..end])
}

fn emulated_job(workflow: &str) -> &str {
    let start = workflow.find("\n  emulated:\n").expect("job emulated");
    let rest = &workflow[start + 1..];
    // The next job starts with a line of exactly two spaces and a name.
    let end = rest
        .match_indices("\n  ")
        .map(|(i, _)| i + 1)
        .find(|&i| rest[i + 2..].starts_with(|c: char| c.is_ascii_lowercase()))
        .unwrap_or(rest.len());
    &rest[..end]
}

const TARGETS: [&str; 5] = [
    "i686-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "s390x-unknown-linux-gnu",
    "riscv64gc-unknown-linux-gnu",
    "powerpc64le-unknown-linux-gnu",
];

#[test]
fn every_target_of_the_emulated_job_has_a_table() {
    let config = read(".github/cross.toml");
    for target in TARGETS {
        assert!(
            table(&config, target).is_some(),
            "missing table for {target}"
        );
    }
}

#[test]
fn s390x_and_powerpc64le_run_natively() {
    let config = read(".github/cross.toml");
    for target in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let body = table(&config, target).expect("table");
        assert!(
            body.lines().any(|l| l.trim() == r#"runner = "native""#),
            "{target} lost runner = \"native\""
        );
    }
}

#[test]
fn the_emulated_job_sets_cross_config_after_the_qemu_install() {
    let workflow = read(".github/workflows/release-ci.yml");
    let job = emulated_job(&workflow);
    assert!(
        job.contains("CROSS_CONFIG"),
        "job emulated does not set CROSS_CONFIG"
    );
    let install = job
        .find("Install QEMU handlers and cross")
        .expect("QEMU step");
    let test = job.find("cross test").expect("cross test step");
    assert!(
        install < test,
        "QEMU handlers must be installed before cross test"
    );
}
