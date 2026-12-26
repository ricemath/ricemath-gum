//! Link check of the README and the guide pages. It reads files outside the crate package, so the
//! package leaves it out and `tools/gate.sh` runs it.
#![cfg(test)]

#[test]
fn readme_and_guide_links_resolve_inside_repository() {
    // Given README and guide links, when resolved relative to each page, then every target exists locally.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split_once(')').unwrap().0;
            if target.starts_with("https://") || target.starts_with('#') {
                continue; // Absolute links and links inside the page need no local file.
            }
            let target = target.split(['#', '?']).next().unwrap();
            let resolved = page
                .parent()
                .unwrap()
                .join(target)
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {target}: {error}", page.display()));
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
}
