//! `cargo verify`: the repository's gate, the same command on Windows, macOS and Linux.

mod nsh;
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
    let command = std::env::args().nth(1).unwrap_or_default();
    if command != "verify" {
        eprintln!("usage: cargo verify");
        return ExitCode::from(2);
    }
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

/// The Python 3 to run the tools with: `$PYTHON`, else the first of `python3` and `python` that runs.
fn python() -> Result<String, String> {
    let candidates = match std::env::var("PYTHON") {
        Ok(chosen) => vec![chosen],
        Err(_) => vec!["python3".to_string(), "python".to_string()],
    };
    for candidate in &candidates {
        let out = Command::new(candidate).arg("--version").output();
        if let Ok(out) = out
            && out.status.success()
            && String::from_utf8_lossy(&out.stdout).starts_with("Python 3")
        {
            return Ok(candidate.clone());
        }
    }
    Err(format!(
        "no Python 3 among {}; set PYTHON",
        candidates.join(", ")
    ))
}

/// The nsh apps under `apps/`.
fn apps(root: &Path) -> Result<Vec<PathBuf>, String> {
    let dir = root.join("apps");
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut apps: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("nsh.json").is_file())
        .collect();
    apps.sort();
    Ok(apps)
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
    let dir = root.join("tools");
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("read {}: {e}", dir.display()))?;
    let mut found = Vec::new();
    for tool in entries.flatten().map(|e| e.path()) {
        let files =
            std::fs::read_dir(&tool).map_err(|e| format!("read {}: {e}", tool.display()))?;
        if files
            .flatten()
            .any(|f| f.file_name().to_string_lossy().starts_with("test_"))
        {
            found.push(tool);
        }
    }
    found.sort();
    Ok(found)
}

fn test(root: &Path) -> Result<(), String> {
    cargo(root, &["test", "--workspace"])?;
    let python = python()?;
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

/// The rules in AGENTS.md a machine can check; unused Rust and TSX code fail lint and type check.
fn mechanical_rules(root: &Path) -> Result<(), String> {
    let problems = rules::check(root)?;
    for problem in &problems {
        eprintln!("verify: {problem}");
    }
    if !problems.is_empty() {
        return Err(format!("{} mechanical rule problems", problems.len()));
    }
    let python_files: Vec<PathBuf> = rules::files(root)?
        .into_iter()
        .filter(|p| p.extension().is_some_and(|e| e == "py"))
        .collect();
    run(Command::new(python()?)
        .arg(root.join("xtask/unused.py"))
        .args(&python_files)
        .current_dir(root))
}

/// `manifest.json` and the gallery catalog are what `manifest.py build` writes, with no name twice.
fn manifest(root: &Path) -> Result<(), String> {
    let outputs = [
        root.join("manifest.json"),
        root.join("apps/gallery/catalog.ts"),
    ];
    let read = |p: &Path| std::fs::read(p).map_err(|e| format!("read {}: {e}", p.display()));
    let before = outputs
        .iter()
        .map(|p| read(p))
        .collect::<Result<Vec<_>, _>>()?;
    let built = run(Command::new(python()?)
        .args(["tools/manifest/manifest.py", "build"])
        .current_dir(root));
    let after = outputs
        .iter()
        .map(|p| read(p))
        .collect::<Result<Vec<_>, _>>()?;
    for (path, old) in outputs.iter().zip(&before) {
        std::fs::write(path, old).map_err(|e| format!("restore {}: {e}", path.display()))?;
    }
    built?;
    let stale: Vec<String> = outputs
        .iter()
        .zip(before.iter().zip(&after))
        .filter(|(_, (b, a))| b != a)
        .map(|(p, _)| p.display().to_string())
        .collect();
    if !stale.is_empty() {
        return Err(format!(
            "{} differ from what manifest.py build writes; run it and commit",
            stale.join(", ")
        ));
    }
    let entries: Vec<serde_json::Value> =
        serde_json::from_slice(&before[0]).map_err(|e| format!("manifest.json: {e}"))?;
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
