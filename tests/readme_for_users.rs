//! README checks for crate users: crates.io shows README.md as the crate page.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    README
        .find(&format!("\n{heading}\n"))
        .unwrap_or_else(|| panic!("missing heading: {heading}"))
}

#[test]
fn readme_starts_with_crate_name_and_sections_are_in_order() {
    // Given the README, when read, then the crate name, the Languages line and the description come first.
    assert_eq!(README.lines().next(), Some("# ricemath-gum"));
    let languages = README.find("**Languages:**").expect("no Languages line");
    let install = position("## Install");
    assert!(languages < install, "Languages line after Install");
    assert!(
        README[languages..install].contains("calculates"),
        "no description"
    );
    let order = [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ];
    let mut last = 0;
    for heading in order {
        let start = position(heading);
        assert!(start > last, "order: {heading}");
        last = start;
    }
    let cargo_add = README.find("cargo add ricemath-gum").unwrap();
    assert!(install < cargo_add && cargo_add < position("## Quick start"));
    assert!(README.contains("ricemath-gum = \"0.1\""));
    assert!(!README.contains("\n## Other languages\n"));
}

#[test]
fn readme_release_notes_have_dates_and_footer_has_links() {
    // Given the README, when searched, then it has dated release notes, the footer and no progress table.
    let notes = &README[position("## Release notes")..position("## Help")];
    assert!(notes.contains("0.1.2 (2026-12-14)"));
    assert!(notes.contains("0.1.1 (2026-12-08)") && notes.contains("0.1.0 (2026-12-08)"));
    assert!(notes.contains("CHANGELOG.md"));
    assert!(README.contains("justanyone.com"));
    assert!(README.contains("Copyright (c) 2026 Kevin J. Rice"));
    assert!(README.contains("MIT") && README.contains("Apache"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
    assert!(!README.contains("Status:"));
}

#[test]
fn readme_has_no_repository_work_text() {
    // Given the README, when searched, then no text about repository work or publish state occurs.
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "banned text: {banned}");
    }
}
