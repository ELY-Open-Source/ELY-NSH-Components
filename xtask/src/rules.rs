//! The repository's mechanical rules: file length, comment length, in-repository Markdown links, fixtures that mount at once, app scripts under type checking.

use crate::{comments, fixtures, lexers, links, py};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Lines a hand-written source file may have.
pub const MAX_LINES: usize = 1000;

/// Files a tool writes, exempt from the rules for hand-written sources.
const GENERATED: &[&str] = &["apps/gallery/catalog.ts"];

/// Extensions of scripts, which nsh type checks in apps.
pub const SCRIPTS: &[&str] = &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// Endings of TypeScript declaration files, which `skipLibCheck` leaves unchecked.
const DECLARATIONS: &[&str] = &[".d.ts", ".d.mts", ".d.cts"];

/// Extensions of the other source files.
const SOURCES: &[&str] = &["rs", "swift", "py", "toml", "yml", "yaml"];

/// Where the gallery's test fixtures live: modules a test `open`s.
const FIXTURES: &str = "apps/gallery/tests/";

/// What git lists in the checkout at `root`, tracked or untracked and not ignored; git itself leaves `.cindy-worktrees` out.
fn listed(root: &Path) -> Result<Vec<String>, String> {
    let out = Command::new("git")
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
            "--deduplicate",
            "--",
            ".",
            ":(exclude).cindy-worktrees",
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
    Ok(text
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect())
}

/// The files git lists in the checkout at `root`, as paths from `root` with `/`; a tracked file deleted from the worktree is left out, any other failed lookup is an error.
pub fn files(root: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for path in listed(root)? {
        if crate::is_file(&root.join(&path))? {
            found.push(path);
        }
    }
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
            problems.extend(at(links::missing(root, &path, &read(&path)?)?));
            continue;
        }
        let script = SCRIPTS.contains(&ext);
        if !(script || SOURCES.contains(&ext)) || GENERATED.contains(&shown.as_str()) {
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
            _ if script => problems.extend(at(comments::script(&path, &text)?)),
            "swift" => problems.extend(at(comments::judged(&text, &lexers::swift(&text)))),
            "toml" => problems.extend(at(comments::judged(&text, &lexers::toml(&text)))),
            _ => problems.extend(at(comments::judged(&text, &lexers::yaml(&text)))),
        }
        let test = shown
            .rsplit('/')
            .next()
            .is_some_and(|name| name.ends_with(&format!(".test.{ext}")));
        if script && shown.starts_with(FIXTURES) && !test {
            problems.extend(at(fixtures::awaits_before_mount(&path, &text)?));
        }
    }
    problems.extend(py::comments(root, &python)?);
    Ok(problems)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))
}

/// The scripts git lists under the app at `app` (a path from `root`) whose type check is off: not among `checked`, the files tsc reads as `--listFilesOnly` prints them, or switched off by `options`, its resolved `compilerOptions` (`noCheck`, `checkJs`, `skipLibCheck`), or by `@ts-nocheck`.
pub fn unchecked(
    root: &Path,
    app: &str,
    files: &[String],
    checked: &[String],
    options: &serde_json::Value,
) -> Result<Vec<String>, String> {
    let canonical =
        |p: &Path| std::fs::canonicalize(p).map_err(|e| format!("resolve {}: {e}", p.display()));
    let typed: HashSet<PathBuf> = checked
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| canonical(Path::new(line)))
        .collect::<Result<_, _>>()?;
    let mut missing = Vec::new();
    if options["noCheck"] == true {
        missing.push(format!("{app}: noCheck turns type checking off"));
    }
    for file in files {
        let ext = Path::new(file)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default();
        if !SCRIPTS.contains(&ext) || !file.starts_with(&format!("{app}/")) {
            continue;
        }
        let path = root.join(file);
        if !typed.contains(&canonical(&path)?) {
            missing.push(format!(
                "{file}: not among the files nsh check reads for {app}"
            ));
        } else if matches!(ext, "js" | "jsx" | "mjs" | "cjs") && options["checkJs"] != true {
            missing.push(format!(
                "{file}: read but not checked; {app} has checkJs off"
            ));
        } else if DECLARATIONS.iter().any(|d| file.ends_with(d)) && options["skipLibCheck"] == true
        {
            missing.push(format!(
                "{file}: a declaration file, which skipLibCheck leaves unchecked"
            ));
        } else if comments::mention(&path, &read(&path)?, "@ts-nocheck")? {
            missing.push(format!("{file}: @ts-nocheck turns its type check off"));
        }
    }
    Ok(missing)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh tree under the repository's `.tmp/`, removed when dropped.
    struct Tree(PathBuf);

    impl Tree {
        fn new(name: &str) -> Tree {
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("..")
                .join(".tmp");
            let dir = root.join(format!("xtask-{name}-{}", std::process::id()));
            if dir.try_exists().unwrap() {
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
    fn review2_2_every_app_script_git_lists_must_be_in_the_type_checked_files() {
        let tree = Tree::new("js");
        std::fs::create_dir_all(tree.0.join("apps/demo/lib")).unwrap();
        for file in ["host.js", "lib/x.mjs", "lib/y.cjs", "lib/z.ts", "lib/w.jsx"] {
            tree.write(&format!("apps/demo/{file}"), "export const a = 1;\n");
        }
        let absolute = |file: &str| {
            std::fs::canonicalize(tree.0.join("apps/demo").join(file))
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/")
        };
        let checked = vec![absolute("host.js"), absolute("lib/z.ts"), String::new()];
        let files = files(&tree.0).unwrap();
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &checked, &checks_js()),
            Ok(vec![
                "apps/demo/lib/w.jsx: not among the files nsh check reads for apps/demo"
                    .to_string(),
                "apps/demo/lib/x.mjs: not among the files nsh check reads for apps/demo"
                    .to_string(),
                "apps/demo/lib/y.cjs: not among the files nsh check reads for apps/demo"
                    .to_string(),
            ])
        );
        let all: Vec<String> = ["host.js", "lib/x.mjs", "lib/y.cjs", "lib/z.ts", "lib/w.jsx"]
            .iter()
            .map(|f| absolute(f))
            .collect();
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &all, &checks_js()),
            Ok(vec![])
        );
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &all, &serde_json::json!({})),
            Ok(vec![
                "apps/demo/host.js: read but not checked; apps/demo has checkJs off".to_string(),
                "apps/demo/lib/w.jsx: read but not checked; apps/demo has checkJs off".to_string(),
                "apps/demo/lib/x.mjs: read but not checked; apps/demo has checkJs off".to_string(),
                "apps/demo/lib/y.cjs: read but not checked; apps/demo has checkJs off".to_string(),
            ])
        );
        tree.write(
            "apps/demo/lib/z.ts",
            "// @ts-nocheck\nexport const a = 1;\n",
        );
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &all, &checks_js()),
            Ok(vec![
                "apps/demo/lib/z.ts: @ts-nocheck turns its type check off".to_string()
            ])
        );
        tree.write("apps/demo/lib/z.ts", "export const a = \"@ts-nocheck\";\n");
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &all, &checks_js()),
            Ok(vec![])
        );
    }

    fn checks_js() -> serde_json::Value {
        serde_json::json!({ "checkJs": true, "skipLibCheck": true })
    }

    #[test]
    fn r01_1_settings_that_switch_type_checking_off_fail() {
        let tree = Tree::new("nocheck");
        std::fs::create_dir_all(tree.0.join("apps/demo/types")).unwrap();
        tree.write("apps/demo/App.tsx", "export const a = 1;\n");
        let files = files(&tree.0).unwrap();
        let listed = |files: &[&str]| -> Vec<String> {
            files
                .iter()
                .map(|f| {
                    std::fs::canonicalize(tree.0.join("apps/demo").join(f))
                        .unwrap()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect()
        };
        let app = listed(&["App.tsx"]);
        let options = serde_json::json!({ "checkJs": true, "noCheck": true });
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &app, &options),
            Ok(vec![
                "apps/demo: noCheck turns type checking off".to_string()
            ])
        );
        let options =
            serde_json::json!({ "checkJs": true, "noCheck": false, "skipDefaultLibCheck": true });
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &app, &options),
            Ok(vec![])
        );
        tree.write(
            "apps/demo/types/host.d.ts",
            "export declare const a: number;\n",
        );
        tree.write(
            "apps/demo/types/more.d.mts",
            "export declare const b: number;\n",
        );
        let files = super::files(&tree.0).unwrap();
        let all = listed(&["App.tsx", "types/host.d.ts", "types/more.d.mts"]);
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &all, &checks_js()),
            Ok(vec![
                "apps/demo/types/host.d.ts: a declaration file, which skipLibCheck leaves unchecked"
                    .to_string(),
                "apps/demo/types/more.d.mts: a declaration file, which skipLibCheck leaves unchecked"
                    .to_string(),
            ])
        );
        let options = serde_json::json!({ "checkJs": true });
        assert_eq!(
            unchecked(&tree.0, "apps/demo", &files, &all, &options),
            Ok(vec![])
        );
    }

    #[test]
    fn review2_5_git_itself_leaves_the_worktrees_directory_out() {
        let tree = Tree::new("worktrees");
        std::fs::remove_file(tree.0.join(".git/info/exclude")).unwrap();
        std::fs::create_dir_all(tree.0.join(".cindy-worktrees/x")).unwrap();
        tree.write(
            ".cindy-worktrees/x/bad.rs",
            &"fn a() {}\n".repeat(MAX_LINES + 1),
        );
        let raw = listed(&tree.0).unwrap();
        assert!(
            raw.iter().all(|p| !p.starts_with(".cindy-worktrees")),
            "{raw:?}"
        );
        assert!(tree.problems().is_empty());
    }

    #[test]
    fn review2_6_a_tracked_file_deleted_from_the_worktree_is_left_out() {
        let tree = Tree::new("deleted");
        tree.write("gone.rs", "fn a() {}\n");
        git(&tree, &["add", "gone.rs"]);
        std::fs::remove_file(tree.0.join("gone.rs")).unwrap();
        assert!(listed(&tree.0).unwrap().contains(&"gone.rs".to_string()));
        assert!(!files(&tree.0).unwrap().contains(&"gone.rs".to_string()));
    }

    #[test]
    fn review2_7_a_swift_string_holding_a_comment_marker_is_text() {
        let tree = Tree::new("swift");
        tree.write("a.swift", "let marker = \"/*\"\nlet b = 1\n");
        assert!(tree.problems().is_empty());
        tree.write("a.swift", "let a = 1 /* one\n two */\n");
        assert_eq!(tree.problems(), ["a.swift:1: a block comment of 2 lines"]);
    }

    #[test]
    fn every_source_extension_is_held_to_the_length_rule() {
        let tree = Tree::new("extensions");
        for ext in SCRIPTS.iter().chain(SOURCES) {
            let file = format!("long.{ext}");
            tree.write(&file, &"x = 1\n".repeat(MAX_LINES + 1));
            assert_eq!(
                tree.problems(),
                [format!("{file}: 1001 lines, more than 1000")]
            );
            std::fs::remove_file(tree.0.join(&file)).unwrap();
        }
    }

    #[test]
    fn a_fixture_in_any_script_language_is_checked_and_tests_are_not() {
        let tree = Tree::new("fixture-kinds");
        std::fs::create_dir_all(tree.0.join("apps/gallery/tests")).unwrap();
        let text = "const only = await Storage.getItem(\"only\");\nmount(F);\n";
        for file in ["probe.ts", "probe.jsx", "probe.mjs"] {
            let path = format!("apps/gallery/tests/{file}");
            tree.write(&path, text);
            assert_eq!(
                tree.problems(),
                [format!(
                    "{path}:1: a top-level await before mount; read launch values from host.params"
                )]
            );
            std::fs::remove_file(tree.0.join(&path)).unwrap();
        }
        tree.write("apps/gallery/tests/Probe.test.ts", text);
        assert!(tree.problems().is_empty());
    }

    #[test]
    fn r01_2_only_a_name_ending_in_test_and_a_script_extension_is_a_test() {
        let tree = Tree::new("fixture-names");
        std::fs::create_dir_all(tree.0.join("apps/gallery/tests/fixtures")).unwrap();
        std::fs::create_dir_all(tree.0.join("apps/gallery/tests/a.test.dir")).unwrap();
        let text = "const only = await Storage.getItem(\"only\");\nmount(F);\n";
        for path in [
            "apps/gallery/tests/fixtures/Calendar.test.fixture.tsx",
            "apps/gallery/tests/a.test.dir/probe.tsx",
            "apps/gallery/tests/probe.test.md.tsx",
        ] {
            tree.write(path, text);
            assert_eq!(
                tree.problems(),
                [format!(
                    "{path}:1: a top-level await before mount; read launch values from host.params"
                )]
            );
            std::fs::remove_file(tree.0.join(path)).unwrap();
        }
        for path in [
            "apps/gallery/tests/fixtures/Calendar.test.tsx",
            "apps/gallery/tests/Probe.test.mjs",
            "apps/gallery/tests/Probe.test.cts",
        ] {
            tree.write(path, text);
            assert!(tree.problems().is_empty(), "{path}");
            std::fs::remove_file(tree.0.join(path)).unwrap();
        }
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
