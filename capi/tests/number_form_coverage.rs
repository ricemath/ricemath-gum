//! The shared list drives C exports, examples and documented exclusions.
#![cfg(test)]
use std::path::Path;
use std::process::Command;

#[test]
fn shared_index_has_exports_or_documented_exclusions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for generator in ["tools/gen_capi_number_forms.py", "tools/gen_capi.py"] {
        let output = Command::new("python3")
            .args(["-I", generator, "--check"])
            .current_dir(root)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stdout)
        );
    }
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let report = std::fs::read_to_string(root.join("docs/c-number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_gum.h")).unwrap();
    for row in index.lines().skip(1) {
        let name = row.split('\t').nth(1).unwrap();
        let entry = report
            .lines()
            .skip(1)
            .find(|line| line.split('\t').next() == Some(name))
            .unwrap();
        let fields: Vec<_> = entry.split('\t').collect();
        for (column, suffix) in [(1, "_f32"), (2, "_ratio"), (3, "_i64")] {
            if fields[column] == "-" {
                assert!(!fields[4].is_empty(), "{name}{suffix} has no reason");
            } else {
                assert!(
                    header.contains(&format!("rm_gum_{name}{suffix}(")),
                    "{name}{suffix}"
                );
            }
        }
    }
}
