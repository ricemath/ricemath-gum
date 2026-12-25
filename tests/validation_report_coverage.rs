//! Checks that every function documented in `docs/pages/functions.md` is either
//! recorded in `docs/validation-report.json` or listed in `NOT_IN_REPORT` with a reason.
#![cfg(test)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// Documented functions that intentionally have no entry in `docs/validation-report.json`,
/// paired with a short reason. Every entry must be absent from the report.
const NOT_IN_REPORT: &[(&str, &str)] = &[(
    "score_class",
    "withdrawn by the owner decision of 2026-12-25; it has no values to report",
)];

fn documented_functions(markdown: &str) -> Vec<String> {
    markdown
        .lines()
        .filter_map(|line| line.strip_prefix("### "))
        .map(|name| name.trim().to_string())
        .filter(|name| !name.is_empty())
        .collect()
}

fn reported_functions(json: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let needle = "\"function\": \"";
    for line in json.lines() {
        if let Some(rest) = line.split_once(needle).map(|(_, tail)| tail)
            && let Some((name, _)) = rest.split_once('"')
        {
            names.insert(name.to_string());
        }
    }
    names
}

fn check_coverage(
    documented: &[String],
    reported: &BTreeSet<String>,
    not_in_report: &[(&str, &str)],
) -> Result<(), String> {
    let mut errors = Vec::new();
    let mut excluded = BTreeMap::new();
    for &(name, reason) in not_in_report {
        if reason.trim().is_empty() {
            errors.push(format!("NOT_IN_REPORT entry {name} has no reason"));
        }
        if excluded.insert(name, reason).is_some() {
            errors.push(format!("NOT_IN_REPORT lists {name} more than once"));
        }
        if reported.contains(name) {
            errors.push(format!(
                "{name} is in both docs/validation-report.json and NOT_IN_REPORT"
            ));
        }
    }
    for name in documented {
        if !reported.contains(name) && !excluded.contains_key(name.as_str()) {
            errors.push(format!(
                "{name} is documented in docs/pages/functions.md but is in neither docs/validation-report.json nor NOT_IN_REPORT"
            ));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

#[test]
fn documented_functions_are_covered() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let functions_md = fs::read_to_string(root.join("docs/pages/functions.md")).unwrap();
    let report_json = fs::read_to_string(root.join("docs/validation-report.json")).unwrap();
    let documented = documented_functions(&functions_md);
    assert!(
        !documented.is_empty(),
        "docs/pages/functions.md must list documented functions"
    );
    let reported = reported_functions(&report_json);
    check_coverage(&documented, &reported, NOT_IN_REPORT).unwrap_or_else(|err| panic!("{err}"));
}

#[test]
fn missing_documented_function_fails() {
    let documented = vec!["alpha".to_string(), "beta".to_string()];
    let reported: BTreeSet<String> = ["alpha".to_string()].into_iter().collect();
    let err = check_coverage(&documented, &reported, &[]).unwrap_err();
    assert!(err.contains("beta"), "{err}");
}

#[test]
fn blank_reason_in_not_in_report_fails() {
    let documented = vec!["alpha".to_string()];
    let reported = BTreeSet::new();
    let err = check_coverage(&documented, &reported, &[("alpha", "   ")]).unwrap_err();
    assert!(err.contains("has no reason"), "{err}");
}

#[test]
fn overlap_between_report_and_not_in_report_fails() {
    let documented = vec!["alpha".to_string()];
    let reported: BTreeSet<String> = ["alpha".to_string()].into_iter().collect();
    let err = check_coverage(&documented, &reported, &[("alpha", "property only")]).unwrap_err();
    assert!(err.contains("both"), "{err}");
}
