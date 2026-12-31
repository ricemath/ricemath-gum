//! Checks that each workflow installs the programs and defines the names that it uses.
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// Split a workflow into (job name, job text) pairs.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_job = line.starts_with("  ")
            && !line.starts_with("   ")
            && line.trim_end().ends_with(':')
            && !line.trim_start().starts_with('#');
        if is_job {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

/// Names `LIB_*` that the text uses.
fn lib_uses(text: &str) -> BTreeSet<String> {
    let mut set = BTreeSet::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == '_');
        if word_start && bytes[i..i + 4] == ['L', 'I', 'B', '_'] {
            let mut j = i;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j] == '_' || bytes[j].is_ascii_digit())
            {
                j += 1;
            }
            set.insert(bytes[i..j].iter().collect());
            i = j;
        } else {
            i += 1;
        }
    }
    set
}

fn defined(text: &str, name: &str) -> bool {
    text.lines()
        .any(|l| l.trim_start().starts_with(&format!("{name}:")))
}

fn first_use(job: &str, pat: &str) -> Option<usize> {
    job.lines()
        .position(|l| !l.trim_start().starts_with('#') && l.contains(pat) && !l.contains("name:"))
}

/// Return the list of faults of one workflow text.
fn faults(file: &str, text: &str) -> Vec<String> {
    let mut bad = Vec::new();
    for name in lib_uses(text) {
        if !defined(text, &name) {
            bad.push(format!("{file}: {name} is used but not defined"));
        }
    }
    for (job, body) in jobs(text) {
        if let Some(use_at) = first_use(&body, "cpanm ") {
            let install = body.lines().position(|l| l.contains("name: Install cpanm"));
            if install.is_none_or(|p| p >= use_at) {
                bad.push(format!(
                    "{file}: job {job} calls cpanm with no earlier Install cpanm step"
                ));
            }
            if !(body.contains("PERL5LIB=") && body.contains("GITHUB_ENV")) {
                bad.push(format!(
                    "{file}: job {job} does not set PERL5LIB in GITHUB_ENV"
                ));
            }
        }
        if let Some(use_at) = first_use(&body, "-m pytest") {
            let install = body
                .lines()
                .position(|l| l.contains("pip install") && l.contains("pytest"));
            if install.is_none_or(|p| p >= use_at) {
                bad.push(format!(
                    "{file}: job {job} runs pytest with no earlier install"
                ));
            }
        }
        let uses_java = ["javac ", "java --", "java -", "mvn "]
            .iter()
            .filter_map(|p| first_use(&body, p))
            .min();
        if let Some(use_at) = uses_java {
            let setup = body.lines().position(|l| l.contains("actions/setup-java@"));
            if setup.is_none_or(|p| p >= use_at) {
                bad.push(format!(
                    "{file}: job {job} uses Java with no earlier setup-java step"
                ));
            }
        }
    }
    bad
}

#[test]
fn workflows_install_what_they_use() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        println!("no .github/workflows folder here (unpacked crate); skipped");
        return;
    }
    let mut bad = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read workflow");
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        bad.extend(faults(&name, &text));
    }
    assert!(bad.is_empty(), "workflow faults:\n{}", bad.join("\n"));
}

#[test]
fn undefined_lib_name_is_named() {
    let text = "env:\n  LIB_A: 1\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let bad = faults("x.yml", text);
    assert_eq!(bad.len(), 1, "{bad:?}");
    assert!(bad[0].contains("LIB_B"));
}

#[test]
fn missing_installs_are_found() {
    let text = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n      - run: mvn package\n      - run: python -m pytest -q\n";
    let bad = faults("x.yml", text);
    assert!(bad.iter().any(|b| b.contains("cpanm")), "{bad:?}");
    assert!(bad.iter().any(|b| b.contains("Java")), "{bad:?}");
    assert!(bad.iter().any(|b| b.contains("pytest")), "{bad:?}");
}
