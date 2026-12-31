//! Tests of `tools/lint.sh` in a temporary git repository with two language folders and a false linter.
//! The unpacked crate file has no `tools/` folder: then each test prints a message and passes.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn script() -> Option<PathBuf> {
    let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools");
    if !tools.is_dir() {
        println!("no tools/ folder (unpacked crate file): test skipped");
        return None;
    }
    let path = tools.join("lint.sh");
    assert!(path.is_file(), "tools/lint.sh is missing");
    Some(path)
}

struct Sandbox {
    root: PathBuf,
    repo: PathBuf,
    bin: PathBuf,
}

impl Sandbox {
    fn new(name: &str, script: &Path) -> Sandbox {
        let root =
            std::env::temp_dir().join(format!("ricemath-lint-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let repo = root.join("repo");
        let bin = root.join("bin");
        fs::create_dir_all(repo.join("tools")).unwrap();
        fs::create_dir_all(repo.join("perl/lib")).unwrap();
        fs::create_dir_all(repo.join("matlab")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(root.join("home")).unwrap();
        fs::copy(script, repo.join("tools/lint.sh")).unwrap();
        fs::write(repo.join("perl/lib/A.pm"), "1;\n").unwrap();
        fs::write(repo.join("matlab/a.m"), "x = 1;\n").unwrap();
        // The false linters: each one exits 1 when the file named in LINT_RED exists in the folder of the run.
        for tool in ["perlcritic", "podchecker", "mh_lint", "mh_style"] {
            let file = bin.join(tool);
            fs::write(
                &file,
                format!("#!/bin/sh\nexit $(test -e \"$PWD/red-{tool}\" && echo 1 || echo 0)\n"),
            )
            .unwrap();
            fs::set_permissions(&file, fs::Permissions::from_mode(0o755)).unwrap();
        }
        let sandbox = Sandbox { root, repo, bin };
        sandbox.git(&["init", "-q"]);
        sandbox.git(&["add", "-A"]);
        sandbox.git(&["commit", "-q", "-m", "first"]);
        sandbox.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        sandbox
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(["-c", "user.name=t", "-c", "user.email=t@example.invalid"])
            .args(args)
            .current_dir(&self.repo)
            .env("HOME", self.root.join("home"))
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?} failed");
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new("sh")
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("HOME", self.root.join("home"))
            .env("PATH", format!("{}:/usr/bin:/bin", self.bin.display()))
            .output()
            .unwrap()
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn text(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn clean_branch_names_no_language() {
    let Some(script) = script() else { return };
    let sb = Sandbox::new("clean", &script);
    let out = sb.run(&[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(!text(&out).contains("lint:"), "{}", text(&out));
}

#[test]
fn a_new_file_lints_only_its_language() {
    let Some(script) = script() else { return };
    let sb = Sandbox::new("new", &script);
    fs::write(sb.repo.join("perl/lib/B.pm"), "1;\n").unwrap();
    let out = sb.run(&[]);
    assert!(out.status.success(), "{}", text(&out));
    assert!(text(&out).contains("lint: perl is done"), "{}", text(&out));
    assert!(!text(&out).contains("matlab"), "{}", text(&out));
    let list = sb.run(&["--list"]);
    assert!(
        text(&list).contains("matlab") && text(&list).contains("perl"),
        "{}",
        text(&list)
    );
}

#[test]
fn a_finding_exits_1_and_names_the_language() {
    let Some(script) = script() else { return };
    let sb = Sandbox::new("red", &script);
    fs::write(sb.repo.join("red-mh_lint"), "").unwrap();
    let out = sb.run(&["--all"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: matlab has findings"),
        "{}",
        text(&out)
    );
    assert!(text(&out).contains("lint: perl is done"), "{}", text(&out));
}

#[test]
fn a_missing_tool_is_an_error() {
    let Some(script) = script() else { return };
    let sb = Sandbox::new("missing", &script);
    fs::remove_file(sb.bin.join("mh_lint")).unwrap();
    let out = sb.run(&["matlab"]);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(
        text(&out).contains("lint: matlab has findings"),
        "{}",
        text(&out)
    );
}
