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

/// The Python 3 to run the tools with: `$PYTHON`, else the first of `python3` and `python` that runs; the error tells why each candidate failed.
pub fn python() -> Result<String, String> {
    let candidates = match std::env::var("PYTHON") {
        Ok(chosen) => vec![chosen],
        Err(_) => vec!["python3".to_string(), "python".to_string()],
    };
    let mut failures = Vec::new();
    for candidate in &candidates {
        match Command::new(candidate).arg("--version").output() {
            Ok(out)
                if out.status.success()
                    && String::from_utf8_lossy(&out.stdout).starts_with("Python 3") =>
            {
                return Ok(candidate.clone());
            }
            Ok(out) => failures.push(format!(
                "{candidate} --version exited with {} and printed {:?}",
                out.status,
                String::from_utf8_lossy(&out.stdout).trim()
            )),
            Err(e) => failures.push(format!("{candidate}: {e}")),
        }
    }
    Err(format!("no Python 3 ({}); set PYTHON", failures.join("; ")))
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
        if !crate::is_dir(&tools().join(format!("{name}-{version}.dist-info")))? {
            absent.push(pin.to_string());
        }
    }
    Ok(absent)
}

/// Points `command`'s temporary files (`TMPDIR`, `TEMP`, `TMP`) at `dir`.
fn temporary_in(command: &mut Command, dir: &Path) {
    for name in ["TMPDIR", "TEMP", "TMP"] {
        command.env(name, dir);
    }
}

/// Installs the pinned checkers into `.tools/py` unless all are there, one caller at a time (tests run in parallel); pip's temporary files stay in `.tmp/`, its cache is the toolchain's.
pub fn ensure() -> Result<(), String> {
    static INSTALL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _one_at_a_time = INSTALL
        .lock()
        .map_err(|_| "an earlier install of the Python checkers panicked".to_string())?;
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
    let there = dir
        .try_exists()
        .map_err(|e| format!("look up {}: {e}", dir.display()))?;
    if there {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("remove {}: {e}", dir.display()))?;
    }
    let scratch = repository().join(format!(".tmp/pip-{}", std::process::id()));
    std::fs::create_dir_all(&scratch).map_err(|e| format!("create {}: {e}", scratch.display()))?;
    let mut pip = Command::new(python()?);
    pip.args([
        "-m",
        "pip",
        "install",
        "--disable-pip-version-check",
        "--no-input",
        "--target",
    ])
    .arg(&dir)
    .arg("-r")
    .arg(repository().join(REQUIREMENTS));
    temporary_in(&mut pip, &scratch);
    let installed = crate::run(&mut pip);
    std::fs::remove_dir_all(&scratch).map_err(|e| format!("remove {}: {e}", scratch.display()))?;
    installed?;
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
    report(Command::new(python()?).arg(script).args(files), root, 3)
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
        Command::new(&python).args(["-m", "vulture"]).args(files),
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

    #[test]
    fn review2_3_temporary_files_of_the_install_land_in_the_given_directory() {
        let scratch = repository().join(format!(".tmp/xtask-scratch-{}", std::process::id()));
        std::fs::create_dir_all(&scratch).unwrap();
        let mut probe = Command::new(python().unwrap());
        probe.args(["-c", "import tempfile; print(tempfile.mkdtemp())"]);
        temporary_in(&mut probe, &scratch);
        let out = probe.output().unwrap();
        let made = String::from_utf8(out.stdout).unwrap();
        let made = Path::new(made.trim());
        let inside = std::fs::canonicalize(made)
            .unwrap()
            .starts_with(std::fs::canonicalize(&scratch).unwrap());
        std::fs::remove_dir_all(&scratch).unwrap();
        assert!(inside, "{}", made.display());
    }

    #[test]
    fn review2_4_an_exemption_covers_its_own_line_and_not_the_name() {
        ensure().unwrap();
        let root = repository().join(format!(".tmp/xtask-noqa-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let quiet = "import http.server\n\n\nclass Quiet(http.server.SimpleHTTPRequestHandler):\n    def log_message(self, *_args) -> None:  # noqa: V105 http.server calls it\n        return\n\n\nclass Other:\n    def log_message(self) -> None:\n        return\n\n\nprint(Quiet, Other)\n";
        std::fs::write(root.join("web.py"), quiet).unwrap();
        let found = unused(&root, &["web.py".to_string()]).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("web.py:10: unused method 'log_message'"),
            "{found:?}"
        );
    }
}
