//! The repository's mechanical rules: file length, comment length, in-repository Markdown links, fixtures that mount at once, JavaScript under type checking.

use crate::{comments, fixtures, links, py};
use std::path::Path;
use std::process::Command;

/// Lines a hand-written source file may have.
pub const MAX_LINES: usize = 1000;

/// Files a tool writes, exempt from the rules for hand-written sources.
const GENERATED: &[&str] = &["apps/gallery/catalog.ts"];

/// Extensions of source files.
const SOURCES: &[&str] = &[
    "rs", "ts", "tsx", "js", "mjs", "swift", "py", "toml", "yml", "yaml",
];

/// Where the gallery's test fixtures live: modules a test `open`s.
const FIXTURES: &str = "apps/gallery/tests/";

/// The files of the checkout at `root` as git sees them, tracked or untracked and not ignored, outside `.cindy-worktrees`, as paths from `root` with `/`.
pub fn files(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--deduplicate",
        ])
        .current_dir(root)
        .output()
        .map_err(|e| format!("run git ls-files in {}: {e}", root.display()))?;
    if !out.status.success() {
        return Err(format!(
            "git ls-files in {} exited with {}: {}",
            root.display(),
            out.status,
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let text = String::from_utf8(out.stdout).map_err(|e| format!("git ls-files: {e}"))?;
    let mut found: Vec<String> = text
        .split('\0')
        .filter(|p| !p.is_empty() && !p.ends_with('/') && !p.starts_with(".cindy-worktrees/"))
        .filter(|p| root.join(p).is_file())
        .map(str::to_string)
        .collect();
    found.sort();
    Ok(found)
}

/// The problems of the checkout at `root`, one line each.
pub fn check(root: &Path) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    let mut python = Vec::new();
    let files = files(root)?;
    for shown in &files {
        let path = root.join(shown);
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let at = |found: Vec<String>| found.into_iter().map(move |p| format!("{shown}:{p}"));
        if ext == "md" {
            problems.extend(at(links::missing(root, &path, &read(&path)?)));
            continue;
        }
        if !SOURCES.contains(&ext) || GENERATED.contains(&shown.as_str()) {
            continue;
        }
        let text = read(&path)?;
        let lines = text.lines().count();
        if lines > MAX_LINES {
            problems.push(format!("{shown}: {lines} lines, more than {MAX_LINES}"));
        }
        match ext {
            "py" => python.push(shown.clone()),
            "rs" => problems.extend(at(comments::rust(&text))),
            "ts" | "tsx" | "js" | "mjs" => problems.extend(at(comments::script(&path, &text)?)),
            "swift" => problems.extend(at(comments::lines(&text, "//", true))),
            _ => problems.extend(at(comments::lines(&text, "#", false))),
        }
        if shown.starts_with(FIXTURES) && ext == "tsx" && !shown.ends_with(".test.tsx") {
            problems.extend(at(fixtures::awaits_before_mount(&path, &text)?));
        }
        if matches!(ext, "js" | "mjs") && shown.starts_with("apps/") {
            problems.extend(unchecked_script(root, shown)?);
        }
    }
    problems.extend(py::comments(root, &python)?);
    Ok(problems)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))
}

/// An app's JavaScript file that its `tsconfig.json` leaves out of type checking.
fn unchecked_script(root: &Path, shown: &str) -> Result<Option<String>, String> {
    let app = shown.split('/').take(2).collect::<Vec<_>>().join("/");
    let config = format!("{app}/tsconfig.json");
    let text = read(&root.join(&config))?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{config}: {e}"))?;
    let options = &json["compilerOptions"];
    let includes_js = json["include"]
        .as_array()
        .is_some_and(|globs| globs.iter().any(|g| g == "**/*.js"));
    let checked = options["allowJs"] == true && options["checkJs"] == true && includes_js;
    Ok((!checked)
        .then(|| format!("{shown}: not type checked; {config} needs allowJs, checkJs and **/*.js")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A fresh tree under the repository's `.tmp/`, removed when dropped.
    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str) -> Tree {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(".tmp");
            let dir = root.join(format!("xtask-{name}-{}", std::process::id()));
            if dir.exists() {
                std::fs::remove_dir_all(&dir).unwrap();
            }
            std::fs::create_dir_all(dir.join("docs")).unwrap();
            let init = Command::new("git")
                .args(["init", "-q"])
                .current_dir(&dir)
                .status()
                .unwrap();
            assert!(init.success());
            std::fs::write(
                dir.join("README.md"),
                "[docs](docs/a.md) ![logo](docs/logo.png)\n",
            )
            .unwrap();
            std::fs::write(
                dir.join("docs/a.md"),
                "[up](../README.md#top) [web](https://nsh.dev)\n",
            )
            .unwrap();
            std::fs::write(dir.join("docs/logo.png"), "").unwrap();
            std::fs::write(
                dir.join("lib.rs"),
                "/// Doc.\n/// More doc.\n// One line.\nfn a() {}\n",
            )
            .unwrap();
            Tree(dir)
        }

        fn write(&self, path: &str, text: &str) -> &Tree {
            std::fs::write(self.0.join(path), text).unwrap();
            self
        }

        fn problems(&self) -> Vec<String> {
            check(&self.0).unwrap()
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn a_tree_that_keeps_the_rules_passes() {
        assert_eq!(Tree::new("clean").problems(), Vec::<String>::new());
    }

    #[test]
    fn a_hand_written_source_of_1001_lines_fails_and_1000_pass() {
        let tree = Tree::new("long");
        assert!(
            tree.write("long.rs", &"fn a() {}\n".repeat(MAX_LINES))
                .problems()
                .is_empty()
        );
        assert_eq!(
            tree.write("long.rs", &"fn a() {}\n".repeat(MAX_LINES + 1))
                .problems(),
            ["long.rs: 1001 lines, more than 1000"]
        );
    }

    #[test]
    fn a_generated_file_may_be_long() {
        let text = format!(
            "{} Generated by a tool.\n{}",
            "//",
            "x;\n".repeat(MAX_LINES + 1)
        );
        let tree = Tree::new("generated");
        std::fs::create_dir_all(tree.0.join("apps/gallery")).unwrap();
        assert!(
            tree.write("apps/gallery/catalog.ts", &text)
                .problems()
                .is_empty()
        );
    }

    #[test]
    fn a_two_line_comment_fails_in_each_language() {
        let tree = Tree::new("comment");
        for (file, marker) in [
            ("a.rs", "//"),
            ("a.tsx", "//"),
            ("a.py", "#"),
            ("a.toml", "#"),
        ] {
            tree.write(file, &format!("x = 1\n{marker} one\n{marker} two\ny = 2\n"));
            assert_eq!(tree.problems(), [format!("{file}:2: a comment of 2 lines")]);
            std::fs::remove_file(tree.0.join(file)).unwrap();
        }
    }

    #[test]
    fn a_block_comment_over_two_lines_fails_and_a_doc_block_passes() {
        let tree = Tree::new("block");
        tree.write("a.ts", &format!("{} one\n two */\nlet a = 1;\n", "/*"));
        assert_eq!(tree.problems(), ["a.ts:1: a block comment of 2 lines"]);
        tree.write("a.ts", "/** One.\n * Two.\n */\nlet a = 1;\n");
        assert!(tree.problems().is_empty());
    }

    #[test]
    fn a_broken_markdown_link_or_image_fails() {
        let tree = Tree::new("links");
        tree.write("docs/b.md", "See [gone](missing.md).\n");
        assert_eq!(tree.problems(), ["docs/b.md:1: missing.md does not exist"]);
        tree.write("docs/b.md", "![shot](../shots/x.png)\n");
        assert_eq!(
            tree.problems(),
            ["docs/b.md:1: ../shots/x.png does not exist"]
        );
    }

    #[test]
    fn a_fixture_that_awaits_storage_before_mount_fails() {
        let tree = Tree::new("fixture");
        std::fs::create_dir_all(tree.0.join("apps/gallery/tests")).unwrap();
        let fixture = "apps/gallery/tests/probe.tsx";
        tree.write(
            fixture,
            "const only = await Storage.getItem(\"only\");\nmount(Fixture);\n",
        );
        assert_eq!(
            tree.problems(),
            [
                "apps/gallery/tests/probe.tsx:1: a top-level await before mount; read launch values from host.params"
            ]
        );
        tree.write(
            fixture,
            "const only = host.params.only ?? null;\nmount(Fixture);\n",
        );
        assert!(tree.problems().is_empty());
        let stage = "const name = host.params.demo;\nconst Demo = (await entry.demo()).default;\nmount(() => <Demo />);\n";
        assert!(tree.write(fixture, stage).problems().is_empty());
        let after = "mount(Fixture);\nconst later = await Storage.getItem(\"x\");\n";
        assert!(tree.write(fixture, after).problems().is_empty());
        let test = "const app = await open(\"./probe.tsx\");\n";
        assert!(
            tree.write("apps/gallery/tests/Probe.test.tsx", test)
                .problems()
                .is_empty()
        );
    }

    fn git(tree: &Tree, args: &[&str]) {
        let status = std::process::Command::new("git")
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .current_dir(&tree.0)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    #[test]
    fn review_3_a_tracked_file_an_ignore_rule_names_is_still_checked() {
        let tree = Tree::new("tracked");
        std::fs::create_dir_all(tree.0.join("gen")).unwrap();
        tree.write(".gitignore", "gen/\n");
        tree.write("gen/big.rs", &"fn a() {}\n".repeat(MAX_LINES + 1));
        git(&tree, &["add", "-f", "gen/big.rs"]);
        assert_eq!(tree.problems(), ["gen/big.rs: 1001 lines, more than 1000"]);
    }

    #[test]
    fn review_4_a_first_line_saying_generated_by_exempts_nothing() {
        let text = format!(
            "{} Generated by hand from notes.\n{}",
            "//",
            "x;\n".repeat(MAX_LINES + 1)
        );
        let tree = Tree::new("notgenerated");
        assert_eq!(
            tree.write("notes.ts", &text).problems(),
            ["notes.ts: 1002 lines, more than 1000"]
        );
    }

    #[test]
    fn review_5_an_await_on_the_next_line_or_beside_a_demo_call_fails() {
        let tree = Tree::new("awaits");
        std::fs::create_dir_all(tree.0.join("apps/gallery/tests")).unwrap();
        let fixture = "apps/gallery/tests/probe.tsx";
        tree.write(
            fixture,
            "const only =\n  await Storage.getItem(\"only\");\nmount(Fixture);\n",
        );
        assert_eq!(
            tree.problems(),
            [
                "apps/gallery/tests/probe.tsx:2: a top-level await before mount; read launch values from host.params"
            ]
        );
        tree.write(
            fixture,
            "const a = await Storage.getItem(\"a\"), b = entry.demo();\nmount(Fixture);\n",
        );
        assert_eq!(
            tree.problems(),
            [
                "apps/gallery/tests/probe.tsx:1: a top-level await before mount; read launch values from host.params"
            ]
        );
    }

    #[test]
    fn review_6_a_block_comment_opened_after_code_fails() {
        let tree = Tree::new("trailing");
        tree.write("a.tsx", &format!("let a = 1; {} one\n two */\n", "/*"));
        assert_eq!(tree.problems(), ["a.tsx:1: a block comment of 2 lines"]);
    }

    #[test]
    fn review_7_html_images_and_parentheses_in_paths_are_read_as_markdown_does() {
        let tree = Tree::new("markdown");
        tree.write("c.md", "<img src='./missing.png'>\n");
        assert_eq!(tree.problems(), ["c.md:1: ./missing.png does not exist"]);
        tree.write("docs/a(b).md", "x\n");
        tree.write("c.md", "[ref](docs/a(b).md)\n");
        assert!(tree.problems().is_empty());
    }

    #[test]
    fn review_10_an_app_javascript_file_outside_type_checking_fails() {
        let tree = Tree::new("js");
        std::fs::create_dir_all(tree.0.join("apps/demo")).unwrap();
        tree.write("apps/demo/nsh.json", "{}\n");
        tree.write("apps/demo/host.js", "export const a = 1;\n");
        tree.write(
            "apps/demo/tsconfig.json",
            "{ \"include\": [\"**/*.ts\", \"**/*.tsx\"] }\n",
        );
        assert_eq!(
            tree.problems(),
            [
                "apps/demo/host.js: not type checked; apps/demo/tsconfig.json needs allowJs, checkJs and **/*.js"
            ]
        );
    }

    #[test]
    fn links_in_code_and_outside_the_repository_are_told_apart() {
        let tree = Tree::new("code");
        tree.write("c.md", "`[a](nope.md)`\n```\n[b](nope.md)\n```\n");
        assert!(tree.problems().is_empty());
        tree.write("c.md", "[out](../../../outside.md)\n");
        assert_eq!(
            tree.problems(),
            ["c.md:1: ../../../outside.md leaves the repository"]
        );
    }
}
