//! README checks for crate users: crates.io shows README.md as the crate page.

const README: &str = include_str!("../README.md");

fn position(heading: &str) -> usize {
    README
        .lines()
        .scan(0usize, |offset, line| {
            let start = *offset;
            *offset += line.len() + 1;
            Some((start, line))
        })
        .find(|(_, line)| *line == heading)
        .map(|(start, _)| start)
        .unwrap_or_else(|| panic!("missing heading: {heading}"))
}

#[test]
fn readme_starts_with_crate_name_and_install_comes_before_example() {
    // Given the README, when read, then the crate name is first and the sections are in order.
    assert_eq!(README.lines().next(), Some("# ricemath-gum"));
    let first_paragraph = README
        .lines()
        .skip(1)
        .find(|line| !line.trim().is_empty())
        .unwrap();
    assert!(!first_paragraph.starts_with('#'), "no introduction");
    assert!(first_paragraph.contains("calculates"));
    let install = position("## Install");
    let example = position("## Example");
    let citations = position("## Citations and licence");
    assert!(install < example && example < citations);
    let cargo_add = README.find("cargo add ricemath-gum").unwrap();
    assert!(install < cargo_add && cargo_add < example);
    assert!(README.contains("ricemath-gum = \"0.1\""));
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

#[test]
fn readme_other_languages_follow_example_with_status_and_link() {
    // Given the README, when the language part is read, then each language has a status and a link.
    let Some(other) = README.find("\n## Other languages\n") else {
        return;
    };
    assert!(position("## Example") < other);
    let section = &README[other..position("## Citations and licence")];
    let languages = [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ];
    let mut last = 0;
    for (heading, document) in languages {
        let start = position(heading);
        assert!(start > last, "order: {heading}");
        last = start;
        let body = README[start..].split("\n\n").nth(1).unwrap();
        assert!(body.contains(&format!("]({document})")), "link: {heading}");
        assert!(
            body.contains("Status: complete, not yet published.")
                || body.contains("Status: partial."),
            "status: {heading}"
        );
    }
    assert!(section.len() > last - other);
}
