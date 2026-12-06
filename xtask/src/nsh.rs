//! The nsh CLI in `.tools/nsh`: the release `nsh-toolchain.toml` pins, downloaded and checked when missing.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Deserialize)]
struct Pin {
    version: String,
    url: String,
    archive: BTreeMap<String, Archive>,
}

#[derive(Deserialize)]
struct Archive {
    file: String,
    sha256: String,
}

/// The nsh executable of the checkout at `root`.
pub fn exe(root: &Path) -> PathBuf {
    root.join(".tools/nsh/bin")
        .join(format!("nsh{}", std::env::consts::EXE_SUFFIX))
}

/// Makes sure `.tools/nsh` holds the pinned release: installs it when missing, refuses another version.
pub fn ensure(root: &Path) -> Result<(), String> {
    let pin_file = root.join("nsh-toolchain.toml");
    let text = std::fs::read_to_string(&pin_file)
        .map_err(|e| format!("read {}: {e}", pin_file.display()))?;
    let pin: Pin = toml::from_str(&text).map_err(|e| format!("{}: {e}", pin_file.display()))?;
    let exe = exe(root);
    if !crate::is_file(&exe)? {
        install(root, &pin)?;
    }
    let out = Command::new(&exe)
        .arg("--version")
        .output()
        .map_err(|e| format!("run {}: {e}", exe.display()))?;
    let version = String::from_utf8_lossy(&out.stdout);
    if !out.status.success() || !version.starts_with(&format!("nsh {} ", pin.version)) {
        return Err(format!(
            "{} reports {:?}, nsh-toolchain.toml pins {}",
            exe.display(),
            version.trim(),
            pin.version
        ));
    }
    eprintln!("verify: {}", version.trim());
    Ok(())
}

fn install(root: &Path, pin: &Pin) -> Result<(), String> {
    let platform = format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH);
    let archive = pin.archive.get(&platform).ok_or_else(|| {
        let known: Vec<_> = pin.archive.keys().cloned().collect();
        format!(
            "no nsh {} release for {platform}; nsh-toolchain.toml has {}",
            pin.version,
            known.join(", ")
        )
    })?;
    let url = format!("{}/v{}/{}", pin.url, pin.version, archive.file);
    let work = root
        .join(".tmp")
        .join(format!("nsh-install-{}", std::process::id()));
    std::fs::create_dir_all(&work).map_err(|e| format!("create {}: {e}", work.display()))?;
    let result = (|| {
        eprintln!("verify: downloading {url}");
        let bytes = download(&url)?;
        let digest = format!("{:x}", Sha256::digest(&bytes));
        if digest != archive.sha256 {
            return Err(format!(
                "{} has sha256 {digest}, nsh-toolchain.toml pins {}",
                archive.file, archive.sha256
            ));
        }
        unpack(&archive.file, &bytes, &work)?;
        let unpacked = work.join("nsh");
        let binary = unpacked
            .join("bin")
            .join(format!("nsh{}", std::env::consts::EXE_SUFFIX));
        if !crate::is_file(&binary)? {
            return Err(format!("{} holds no nsh/bin/nsh", archive.file));
        }
        let tools = root.join(".tools");
        std::fs::create_dir_all(&tools).map_err(|e| format!("create {}: {e}", tools.display()))?;
        std::fs::rename(&unpacked, tools.join("nsh"))
            .map_err(|e| format!("move nsh into {}: {e}", tools.display()))?;
        eprintln!("verify: installed nsh {} into .tools/nsh", pin.version);
        Ok(())
    })();
    std::fs::remove_dir_all(&work).map_err(|e| format!("remove {}: {e}", work.display()))?;
    result
}

fn download(url: &str) -> Result<Vec<u8>, String> {
    let response = ureq::get(url)
        .call()
        .map_err(|e| format!("download {url}: {e}"))?;
    let mut bytes = Vec::new();
    response
        .into_body()
        .into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("download {url}: {e}"))?;
    Ok(bytes)
}

fn unpack(file: &str, bytes: &[u8], into: &Path) -> Result<(), String> {
    let failed = |e: &dyn std::fmt::Display| format!("unpack {file}: {e}");
    if file.ends_with(".zip") {
        zip::ZipArchive::new(std::io::Cursor::new(bytes))
            .and_then(|mut z| z.extract(into))
            .map_err(|e| failed(&e))
    } else {
        tar::Archive::new(flate2::read::GzDecoder::new(bytes))
            .unpack(into)
            .map_err(|e| failed(&e))
    }
}

/// Every `tests/*.test.tsx` of the app at `app`, one `nsh test` after another: nsh v0.4.0 takes one file or the whole app, whose request overflows a command line, and parallel runs share `.nsh/test/build`.
pub fn component_tests(root: &Path, app: &Path) -> Result<(), String> {
    let files: Vec<String> = crate::listing(&app.join("tests"))?
        .iter()
        .filter_map(|p| p.file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".test.tsx") || name.ends_with(".test.ts"))
        .collect();
    for (i, file) in files.iter().enumerate() {
        eprintln!("verify: component test {}/{}: {file}", i + 1, files.len());
        run(root, app, &["test", &format!("tests/{file}")])?;
    }
    Ok(())
}

/// Runs nsh with `args` in `dir`, an app of the checkout.
pub fn run(root: &Path, dir: &Path, args: &[&str]) -> Result<(), String> {
    crate::run(Command::new(exe(root)).args(args).current_dir(dir))
}

/// The files the type check of the app at `app` reads, one a line, as tsc's `--listFilesOnly` prints them.
pub fn checked_files(root: &Path, app: &Path) -> Result<Vec<String>, String> {
    Ok(stdout(root, app, &["check", "--", "--listFilesOnly"])?
        .lines()
        .map(str::to_string)
        .collect())
}

/// The `compilerOptions` the type check of the app at `app` resolves, as tsc's `--showConfig` prints them.
pub fn compiler_options(root: &Path, app: &Path) -> Result<serde_json::Value, String> {
    let text = stdout(root, app, &["check", "--", "--showConfig"])?;
    let config: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: --showConfig: {e}", app.display()))?;
    match &config["compilerOptions"] {
        serde_json::Value::Object(_) => Ok(config["compilerOptions"].clone()),
        _ => Err(format!(
            "{}: --showConfig has no compilerOptions",
            app.display()
        )),
    }
}

/// What nsh with `args` in `dir` prints on stdout; its stderr is shown.
fn stdout(root: &Path, dir: &Path, args: &[&str]) -> Result<String, String> {
    let mut command = Command::new(exe(root));
    command
        .args(args)
        .current_dir(dir)
        .stderr(std::process::Stdio::inherit());
    let shown = format!("{command:?}");
    let out = command
        .output()
        .map_err(|e| format!("start {shown}: {e}"))?;
    if !out.status.success() {
        return Err(format!("{shown} exited with {}", out.status));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("{shown}: {e}"))
}
