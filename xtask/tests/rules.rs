//! `xtask rules` started as a process on a copy with one counterexample per rule, and on the same copy without them.

use std::path::{Path, PathBuf};
use std::process::Command;

const SLASHES: &str = "//";

fn tree() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(format!(".tmp/xtask-rules-{}", std::process::id()));
    if root.try_exists().unwrap() {
        std::fs::remove_dir_all(&root).unwrap();
    }
    std::fs::create_dir_all(root.join("apps/gallery/tests")).unwrap();
    let init = Command::new("git")
        .args(["init", "-q"])
        .current_dir(&root)
        .status()
        .unwrap();
    assert!(init.success());
    root
}

fn rules(root: &Path) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .arg("rules")
        .arg(root)
        .output()
        .unwrap();
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn review_8_the_rules_step_exits_non_zero_on_each_counterexample() {
    let root = tree();
    let counterexamples = [
        (
            "long.rs",
            "fn a() {}\n".repeat(1001),
            "long.rs: 1001 lines, more than 1000",
        ),
        (
            "a.rs",
            format!("fn a() {{}}\n{SLASHES} one\n{SLASHES} two\n"),
            "a.rs:2: a comment of 2 lines",
        ),
        (
            "b.py",
            "x = 1\n# one\n# two\n".to_string(),
            "b.py:2: a comment of 2 lines",
        ),
        (
            "c.md",
            "[gone](gone.md)\n".to_string(),
            "c.md:1: gone.md does not exist",
        ),
        (
            "apps/gallery/tests/probe.tsx",
            "const a = await Storage.getItem(\"a\");\nmount(F);\n".to_string(),
            "apps/gallery/tests/probe.tsx:1: a top-level await before mount",
        ),
        (
            "d.py",
            "import os\n".to_string(),
            "'os' imported but unused",
        ),
    ];
    for (path, text, problem) in &counterexamples {
        std::fs::write(root.join(path), text).unwrap();
        let (passed, stderr) = rules(&root);
        assert!(!passed, "{path}: {stderr}");
        assert!(stderr.contains(problem), "{path}: {stderr}");
        std::fs::remove_file(root.join(path)).unwrap();
    }
    let (passed, stderr) = rules(&root);
    std::fs::remove_dir_all(&root).unwrap();
    assert!(passed, "{stderr}");
}
