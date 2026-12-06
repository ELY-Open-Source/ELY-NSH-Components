//! Python: the interpreter, the pinned checkers in `.tools/py`, and the checks run with them.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The pinned checkers, one `name==version` a line, installed with pip into `.tools/py`.
const REQUIREMENTS: &str = "xtask/python-tools.txt";

/// The repository this xtask belongs to, whose `.tools/py` holds the checkers whatever tree is checked.
fn repository() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives in the workspace")
        .to_path_buf()
}

fn tools() -> PathBuf {
    repository().join(".tools/py")
}

/// The Python 3 to run the tools with: `$PYTHON`, else the first of `python3` and `python` that runs.
pub fn python() -> Result<String, String> {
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

/// The pins of `REQUIREMENTS` that `.tools/py` lacks.
fn missing() -> Result<Vec<String>, String> {
    let path = repository().join(REQUIREMENTS);
    let text =
        std::fs::read_to_string(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let mut absent = Vec::new();
    for pin in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (name, version) = pin
            .split_once("==")
            .ok_or_else(|| format!("{REQUIREMENTS}: {pin} is not name==version"))?;
        if !tools().join(format!("{name}-{version}.dist-info")).is_dir() {
            absent.push(pin.to_string());
        }
    }
    Ok(absent)
}

/// Installs the pinned checkers into `.tools/py` unless all are there.
pub fn ensure() -> Result<(), String> {
    let absent = missing()?;
    if absent.is_empty() {
        return Ok(());
    }
    let dir = tools();
    eprintln!(
        "verify: installing {} into {}",
        absent.join(", "),
        dir.display()
    );
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("remove {}: {e}", dir.display()))?;
    }
    crate::run(
        Command::new(python()?)
            .args([
                "-m",
                "pip",
                "install",
                "--disable-pip-version-check",
                "--no-input",
                "--target",
            ])
            .arg(&dir)
            .arg("-r")
            .arg(repository().join(REQUIREMENTS)),
    )?;
    let absent = missing()?;
    if !absent.is_empty() {
        return Err(format!("pip left out {}", absent.join(", ")));
    }
    Ok(())
}

/// Runs `command` in `root`; its output lines when it exits with one of `found` (problems reported), none on 0.
fn report(command: &mut Command, root: &Path, found: i32) -> Result<Vec<String>, String> {
    let shown = format!("{command:?}");
    let out = command
        .current_dir(root)
        .env("PYTHONPATH", tools())
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .map_err(|e| format!("start {shown}: {e}"))?;
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    match out.status.code() {
        Some(0) => Ok(Vec::new()),
        Some(code) if code == found => Ok(text(&out.stdout)
            .lines()
            .chain(text(&out.stderr).lines())
            .map(str::to_string)
            .collect()),
        _ => Err(format!(
            "{shown} exited with {}: {}{}",
            out.status,
            text(&out.stdout),
            text(&out.stderr)
        )),
    }
}

/// Runs of Python comments longer than one line in `files` (paths from `root`), by Python's tokenizer.
pub fn comments(root: &Path, files: &[String]) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let script = repository().join("xtask/comments.py");
    report(Command::new(python()?).arg(script).args(files), root, 1)
}

/// Unused Python in `files` (paths from `root`): pyflakes for names and imports, vulture for definitions across all files.
pub fn unused(root: &Path, files: &[String]) -> Result<Vec<String>, String> {
    if files.is_empty() {
        return Ok(Vec::new());
    }
    let python = python()?;
    let mut found = report(
        Command::new(&python).args(["-m", "pyflakes"]).args(files),
        root,
        1,
    )?;
    found.extend(report(
        Command::new(&python)
            .args(["-m", "vulture"])
            .args(files)
            .arg(repository().join("xtask/vulture_whitelist.py")),
        root,
        3,
    )?);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_9_pinned_checkers_find_unused_python_across_directories() {
        ensure().unwrap();
        let root = repository().join(format!(".tmp/xtask-python-{}", std::process::id()));
        let files = [
            ("tools/a/lib.py", "def helper():\n    return 1\n"),
            (
                "tools/b/run.py",
                "from tools.a.lib import helper\n\nprint(helper())\n",
            ),
            ("local.py", "def f():\n    import os\n    y = 1\n\n\nf()\n"),
            (
                "doc.py",
                "class K:\n    \"\"\"Calls gone().\"\"\"\n\n    def gone(self):\n        return 1\n\n\nK()\n",
            ),
        ];
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let names: Vec<String> = files.iter().map(|(p, _)| p.to_string()).collect();
        let found = unused(&root, &names).unwrap().join("\n");
        std::fs::remove_dir_all(&root).unwrap();
        assert!(found.contains("'os' imported but unused"), "{found}");
        assert!(
            found.contains("local variable 'y' is assigned to but never used"),
            "{found}"
        );
        assert!(found.contains("unused method 'gone'"), "{found}");
        assert!(!found.contains("helper"), "{found}");
    }
}
