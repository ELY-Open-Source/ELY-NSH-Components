//! `cargo verify`: the repository's gate, the same command on Windows, macOS and Linux.

mod comments;
mod fixtures;
mod links;
mod nsh;
mod py;
mod rules;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};
use std::time::Instant;

type Step = fn(&Path) -> Result<(), String>;

const STEPS: &[(&str, Step)] = &[
    ("toolchain", toolchain),
    ("format", |root| cargo(root, &["fmt", "--all", "--check"])),
    ("lint", |root| {
        cargo(
            root,
            &[
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ],
        )
    }),
    ("type check", type_check),
    ("build", build),
    ("test", test),
    ("real run", real_run),
    ("mechanical rules", mechanical_rules),
    ("manifest", manifest),
    ("ely-checks", |root| {
        cargo(root, &["run", "-q", "-p", "ely-checks", "--", "check"])
    }),
];

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["verify"] => verify(),
        ["rules", tree] => match mechanical_rules(Path::new(tree)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("rules: FAIL {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("usage: cargo verify | xtask rules <checkout>");
            ExitCode::from(2)
        }
    }
}

fn verify() -> ExitCode {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the workspace")
        .to_path_buf();
    let start = Instant::now();
    let mut times = Vec::new();
    for (name, step) in STEPS {
        eprintln!("verify: == {name}");
        let began = Instant::now();
        let result = step(&root);
        let took = began.elapsed().as_secs_f64();
        times.push(format!("{name} {took:.1}s"));
        if let Err(e) = result {
            eprintln!("verify: FAIL {name} ({took:.1}s): {e}");
            return ExitCode::FAILURE;
        }
        eprintln!("verify: ok {name} ({took:.1}s)");
    }
    eprintln!(
        "verify: PASS in {:.1}s: {}",
        start.elapsed().as_secs_f64(),
        times.join(", ")
    );
    ExitCode::SUCCESS
}

/// Runs `command` with its output shown; a non-zero exit is an error naming it.
fn run(command: &mut Command) -> Result<(), String> {
    let shown = format!("{command:?}");
    let status = command
        .status()
        .map_err(|e| format!("start {shown}: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("{shown} exited with {status}"))
    }
}

fn cargo(root: &Path, args: &[&str]) -> Result<(), String> {
    run(Command::new(env!("CARGO")).args(args).current_dir(root))
}

/// The entries of `dir`, sorted; an entry that cannot be read is an error.
pub fn listing(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let entries = std::fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    sorted(dir, entries.map(|e| e.map(|e| e.path())))
}

fn sorted(
    dir: &Path,
    entries: impl Iterator<Item = std::io::Result<PathBuf>>,
) -> Result<Vec<PathBuf>, String> {
    let mut paths = entries
        .map(|e| e.map_err(|e| format!("read {}: {e}", dir.display())))
        .collect::<Result<Vec<_>, _>>()?;
    paths.sort();
    Ok(paths)
}

/// The nsh apps under `apps/`.
fn apps(root: &Path) -> Result<Vec<PathBuf>, String> {
    Ok(listing(&root.join("apps"))?
        .into_iter()
        .filter(|p| p.join("nsh.json").is_file())
        .collect())
}

fn toolchain(root: &Path) -> Result<(), String> {
    let tmp = root.join(".tmp");
    std::fs::create_dir_all(&tmp).map_err(|e| format!("create {}: {e}", tmp.display()))?;
    nsh::ensure(root)
}

/// Rust through cargo, each app's TSX through nsh's tsc, unused locals and parameters included.
fn type_check(root: &Path) -> Result<(), String> {
    cargo(root, &["check", "--workspace", "--all-targets"])?;
    for app in apps(root)? {
        nsh::run(
            root,
            &app,
            &["check", "--", "--noUnusedLocals", "--noUnusedParameters"],
        )?;
    }
    Ok(())
}

/// The workspace without xtask, which is running and was built by `cargo verify`; Windows cannot replace a running executable.
fn build(root: &Path) -> Result<(), String> {
    cargo(
        root,
        &[
            "build",
            "--workspace",
            "--all-targets",
            "--exclude",
            "xtask",
        ],
    )?;
    for app in apps(root)? {
        nsh::run(root, &app, &["build"])?;
    }
    Ok(())
}

/// The tool directories with Python tests.
fn python_tests(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    for tool in listing(&root.join("tools"))? {
        if listing(&tool)?
            .iter()
            .filter_map(|f| f.file_name())
            .any(|name| name.to_string_lossy().starts_with("test_"))
        {
            found.push(tool);
        }
    }
    Ok(found)
}

/// xtask's tests apart: its integration tests start the xtask binary, which `--workspace` would rebuild with other features while it runs.
fn test(root: &Path) -> Result<(), String> {
    cargo(root, &["test", "--workspace", "--exclude", "xtask"])?;
    cargo(root, &["test", "-p", "xtask"])?;
    let python = py::python()?;
    for tool in python_tests(root)? {
        run(Command::new(&python)
            .args(["-m", "unittest", "discover", "-s"])
            .arg(&tool)
            .current_dir(root))?;
    }
    Ok(())
}

/// Each app opened headless and walked through by its `App.test.tsx`, then the gallery's component tests.
fn real_run(root: &Path) -> Result<(), String> {
    for app in apps(root)? {
        nsh::run(root, &app, &["test", "App.test.tsx"])?;
    }
    nsh::component_tests(root, &root.join("apps/gallery"))
}

/// The rules in AGENTS.md a machine can check, on the checkout at `root`; unused Rust and TSX (JavaScript included) fail lint and type check, unused Python fails here.
fn mechanical_rules(root: &Path) -> Result<(), String> {
    py::ensure()?;
    let mut problems = rules::check(root)?;
    let python: Vec<String> = rules::files(root)?
        .into_iter()
        .filter(|p| p.ends_with(".py"))
        .collect();
    problems.extend(py::unused(root, &python)?);
    for problem in &problems {
        eprintln!("verify: {problem}");
    }
    if problems.is_empty() {
        Ok(())
    } else {
        Err(format!("{} mechanical rule problems", problems.len()))
    }
}

/// `manifest.json` and the gallery catalog are what `manifest.py build` writes, with no name twice; built into `.tmp/`, tracked files untouched.
fn manifest(root: &Path) -> Result<(), String> {
    let out = root.join(format!(".tmp/manifest-{}", std::process::id()));
    std::fs::create_dir_all(&out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let compared = built_like(root, &out);
    std::fs::remove_dir_all(&out).map_err(|e| format!("remove {}: {e}", out.display()))?;
    let tracked = compared?;
    let entries: Vec<serde_json::Value> =
        serde_json::from_slice(&tracked).map_err(|e| format!("manifest.json: {e}"))?;
    let mut seen = std::collections::HashSet::new();
    for entry in &entries {
        for key in ["id", "name"] {
            let value = entry[key]
                .as_str()
                .ok_or_else(|| format!("manifest.json: an entry without {key}"))?;
            if !seen.insert(format!("{key}:{value}")) {
                return Err(format!("manifest.json: {key} {value} appears twice"));
            }
        }
    }
    eprintln!(
        "verify: manifest.json matches its sources, {} entries",
        entries.len()
    );
    Ok(())
}

/// Runs `manifest.py build --out out` and compares what it writes with the tracked files; the tracked `manifest.json`.
fn built_like(root: &Path, out: &Path) -> Result<Vec<u8>, String> {
    run(Command::new(py::python()?)
        .args(["tools/manifest/manifest.py", "build", "--out"])
        .arg(out)
        .current_dir(root))?;
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("read {}: {e}", p.display()));
    let mut stale = Vec::new();
    for (tracked, built) in [
        ("manifest.json", "manifest.json"),
        ("apps/gallery/catalog.ts", "catalog.ts"),
    ] {
        if read(&root.join(tracked))? != read(&out.join(built))? {
            stale.push(tracked);
        }
    }
    if !stale.is_empty() {
        return Err(format!(
            "{} differ from what manifest.py build writes; run it and commit",
            stale.join(", ")
        ));
    }
    read(&root.join("manifest.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE_BUILD: &str = r#"import sys
from pathlib import Path

args = sys.argv[1:]
out = Path(args[args.index("--out") + 1]) if "--out" in args else None
manifest = out / "manifest.json" if out else Path(__file__).resolve().parents[2] / "manifest.json"
catalog = out / "catalog.ts" if out else Path(__file__).resolve().parents[2] / "apps/gallery/catalog.ts"
manifest.write_text('[{"id": "0001", "name": "A"}]\n', newline="\n")
catalog.write_text("export const catalog = [];\n", newline="\n")
"#;

    #[test]
    fn review_1_the_manifest_check_leaves_tracked_files_alone() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(format!(".tmp/xtask-manifest-{}", std::process::id()));
        std::fs::create_dir_all(root.join("tools/manifest")).unwrap();
        std::fs::create_dir_all(root.join("apps/gallery")).unwrap();
        std::fs::write(root.join("tools/manifest/manifest.py"), FAKE_BUILD).unwrap();
        let tracked = [
            root.join("manifest.json"),
            root.join("apps/gallery/catalog.ts"),
        ];
        std::fs::write(&tracked[0], "[{\"id\": \"0001\", \"name\": \"A\"}]\n").unwrap();
        std::fs::write(&tracked[1], "export const catalog = [];\n").unwrap();
        let state = || {
            tracked
                .iter()
                .map(|p| {
                    (
                        std::fs::read(p).unwrap(),
                        std::fs::metadata(p).unwrap().modified().unwrap(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let before = state();
        assert_eq!(manifest(&root), Ok(()));
        assert_eq!(state(), before);
        std::fs::write(&tracked[1], "export const catalog = [1];\n").unwrap();
        let stale = state();
        assert_eq!(
            manifest(&root),
            Err("apps/gallery/catalog.ts differ from what manifest.py build writes; run it and commit".to_string())
        );
        assert_eq!(state(), stale);
        assert!(listing(&root.join(".tmp")).unwrap().is_empty());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn review_2_an_entry_that_cannot_be_read_is_an_error() {
        let dir = Path::new("d");
        let entries = vec![
            Ok(PathBuf::from("b")),
            Err(std::io::Error::other("denied")),
            Ok(PathBuf::from("a")),
        ];
        assert_eq!(
            sorted(dir, entries.into_iter()),
            Err("read d: denied".to_string())
        );
        let entries = vec![Ok(PathBuf::from("b")), Ok(PathBuf::from("a"))];
        assert_eq!(
            sorted(dir, entries.into_iter()),
            Ok(vec![PathBuf::from("a"), PathBuf::from("b")])
        );
    }
}
