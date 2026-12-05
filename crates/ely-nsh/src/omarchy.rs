//! Omarchy on Linux: the current theme as Omarchy's own commands report it (TASKS.md A13, A48).

use std::{collections::BTreeMap, env, path::PathBuf, process::Command};

/// The palette keys the `omarchy` theme maps; `omarchy-theme-color` resolves each with its fallbacks.
pub const KEYS: [&str; 7] = [
    "background",
    "foreground",
    "accent",
    "muted",
    "selection",
    "lighter_background",
    "dark_foreground",
];

/// A theme as Omarchy resolves it: its display name, light or dark, and its colors by key.
#[derive(Clone, Debug, PartialEq)]
pub struct OmarchyTheme {
    pub name: String,
    pub dark: bool,
    pub colors: BTreeMap<String, [u8; 3]>,
}

/// An Omarchy session: Linux with Omarchy's `omarchy` command on the PATH.
pub fn detected() -> bool {
    cfg!(target_os = "linux") && which("omarchy").is_some()
}

/// The current theme: `omarchy theme current` names it, `omarchy-theme-color --all` resolves its palette.
pub fn current() -> Result<OmarchyTheme, String> {
    let name = run("omarchy", &["theme", "current"])?;
    let theme = parse(name.trim(), &run("omarchy-theme-color", &["--all"])?)?;
    log::info!(
        "ely-nsh: omarchy theme {} ({})",
        theme.name,
        if theme.dark { "dark" } else { "light" }
    );
    Ok(theme)
}

/// What can still be read when the theme cannot: its accent and mode, for the nearest built-in theme.
pub fn hint() -> (Option<[u8; 3]>, Option<bool>) {
    let Ok(out) = run("omarchy-theme-color", &["--all"]) else {
        return (None, None);
    };
    let find = |key: &str| {
        out.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('\t'))
    };
    (
        find("accent").and_then(hex),
        find("mode").map(|m| m == "dark"),
    )
}

/// The file Omarchy writes last on a switch: `THEME_NAME_PATH` in the installed `omarchy-theme-current`.
pub fn name_file() -> Result<PathBuf, String> {
    let script = which("omarchy-theme-current")
        .ok_or_else(|| "omarchy-theme-current is not on the PATH".to_owned())?;
    let source =
        std::fs::read_to_string(&script).map_err(|e| format!("{}: {e}", script.display()))?;
    let home = env::var("HOME").map_err(|e| format!("HOME: {e}"))?;
    name_path(&source, &home).ok_or_else(|| format!("no THEME_NAME_PATH in {}", script.display()))
}

/// Omarchy's finished theme switches: its name file closed after a write or moved into place, seen by inotify.
#[cfg(target_os = "linux")]
pub struct Watch {
    inotify: inotify::Inotify,
    name: std::ffi::OsString,
}

#[cfg(target_os = "linux")]
impl Watch {
    /// Watches the name file's directory, which outlives switches (the theme folder beside it is replaced).
    pub fn new() -> Result<Self, String> {
        Self::on(&name_file()?)
    }

    fn on(file: &std::path::Path) -> Result<Self, String> {
        use inotify::{Inotify, WatchMask};
        let (Some(dir), Some(name)) = (file.parent(), file.file_name()) else {
            return Err(format!("{}: no directory", file.display()));
        };
        let inotify = Inotify::init().map_err(|e| format!("inotify: {e}"))?;
        inotify
            .watches()
            .add(dir, WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO)
            .map_err(|e| format!("inotify {}: {e}", dir.display()))?;
        log::info!("ely-nsh: watching {}", file.display());
        Ok(Self {
            inotify,
            name: name.to_owned(),
        })
    }

    /// Waits up to `timeout` for a finished switch: `true` when one landed. Bounded, so a watch ends with the task that polls it.
    pub fn wait_for(&mut self, timeout: std::time::Duration) -> Result<bool, String> {
        use std::os::fd::AsRawFd;
        let mut ready = libc::pollfd {
            fd: self.inotify.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        let ms = i32::try_from(timeout.as_millis()).map_err(|e| format!("timeout: {e}"))?;
        // SAFETY: one valid pollfd, owned here for the call.
        let n = unsafe { libc::poll(&mut ready, 1, ms) };
        if n < 0 {
            let e = std::io::Error::last_os_error();
            if e.kind() == std::io::ErrorKind::Interrupted {
                return Ok(false);
            }
            return Err(format!("inotify poll: {e}"));
        }
        if n == 0 {
            return Ok(false);
        }
        let mut buffer = [0u8; 4096];
        match self.inotify.read_events(&mut buffer) {
            Ok(events) => Ok(events
                .into_iter()
                .any(|e| e.name == Some(self.name.as_os_str()))),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok(false),
            Err(e) => Err(format!("inotify read: {e}")),
        }
    }
}

/// `THEME_NAME_PATH="…"` of the script's source, `$HOME` expanded.
pub fn name_path(source: &str, home: &str) -> Option<PathBuf> {
    let value = source
        .lines()
        .find_map(|l| l.trim().strip_prefix("THEME_NAME_PATH="))?;
    let value = value.trim().trim_matches('"');
    Some(PathBuf::from(value.replace("$HOME", home)))
}

/// A theme from `omarchy theme current` and `omarchy-theme-color --all` (`key<TAB>value` lines).
pub fn parse(name: &str, colors: &str) -> Result<OmarchyTheme, String> {
    if name.is_empty() || name == "Unknown" {
        return Err(format!("omarchy theme current: {name:?}"));
    }
    let values: BTreeMap<&str, &str> = colors
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            l.split_once('\t')
                .ok_or_else(|| format!("omarchy-theme-color: no tab in {l:?}"))
        })
        .collect::<Result<_, _>>()?;
    let dark = match values.get("mode") {
        Some(&"dark") => true,
        Some(&"light") => false,
        other => return Err(format!("omarchy-theme-color: mode {other:?}")),
    };
    let colors = KEYS
        .iter()
        .map(|key| {
            let value = values
                .get(key)
                .ok_or_else(|| format!("omarchy-theme-color: no {key}"))?;
            let rgb = hex(value).ok_or_else(|| format!("omarchy-theme-color: {key} {value:?}"))?;
            Ok(((*key).to_owned(), rgb))
        })
        .collect::<Result<_, String>>()?;
    Ok(OmarchyTheme {
        name: name.to_owned(),
        dark,
        colors,
    })
}

fn hex(value: &str) -> Option<[u8; 3]> {
    let digits = value
        .strip_prefix('#')
        .filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let byte = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

fn which(name: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
}

fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let shown = || format!("{program} {}", args.join(" "));
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{}: {e}", shown()))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{}: {} {}", shown(), out.status, err.trim()));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("{}: {e}", shown()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn a_written_or_moved_name_file_is_a_switch_and_other_files_are_not() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.tmp/omarchy-watch");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("theme.name");
        let mut watch = Watch::on(&file).unwrap();
        let (sent, seen) = std::sync::mpsc::channel();
        let waiter = std::thread::spawn(move || {
            for _ in 0..2 {
                while !watch
                    .wait_for(std::time::Duration::from_millis(50))
                    .unwrap()
                {}
                sent.send(()).unwrap();
            }
        });
        let quiet = std::time::Duration::from_millis(200);
        std::fs::write(dir.join("theme.other"), "x").unwrap();
        assert!(
            seen.recv_timeout(quiet).is_err(),
            "another file is not a switch"
        );
        std::fs::write(&file, "tokyo-night\n").unwrap();
        seen.recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        std::fs::write(dir.join("next.name"), "nord\n").unwrap();
        std::fs::rename(dir.join("next.name"), &file).unwrap();
        seen.recv_timeout(std::time::Duration::from_secs(2))
            .unwrap();
        waiter.join().unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn hex_takes_six_ascii_hex_digits_only() {
        assert_eq!(hex("#12AbeF"), Some([0x12, 0xab, 0xef]));
        for bad in [
            "#12+345",
            "#0a1\u{e9}f",
            "#12345",
            "#1234567",
            "123456",
            "#12 345",
        ] {
            assert_eq!(hex(bad), None, "{bad}");
        }
    }

    const TOKYO_NIGHT: &str = "accent\t#7aa2f7\nbackground\t#1a1b26\ndark_foreground\t#565f89\n\
        foreground\t#a9b1d6\nlighter_background\t#24283b\nmode\tdark\nmuted\t#414868\n\
        selection\t#292e42\ntheme_type\tdark\n";
    const LATTE: &str = "accent\t#1e66f5\nbackground\t#eff1f5\ndark_foreground\t#9ca0b0\n\
        foreground\t#4c4f69\nlighter_background\t#dce0e8\nmode\tlight\nmuted\t#acb0be\n\
        selection\t#ccd0da\n";

    #[test]
    fn a_dark_and_a_light_theme_parse_with_their_mode() {
        let night = parse("Tokyo Night", TOKYO_NIGHT).unwrap();
        assert!(night.dark);
        assert_eq!(night.colors["accent"], [0x7a, 0xa2, 0xf7]);
        assert_eq!(night.colors.len(), KEYS.len());
        assert!(!parse("Catppuccin Latte", LATTE).unwrap().dark);
    }

    #[test]
    fn missing_or_unreadable_values_are_errors() {
        assert!(parse("Unknown", TOKYO_NIGHT).is_err());
        assert!(
            parse("X", &TOKYO_NIGHT.replace("mode\tdark\n", ""))
                .unwrap_err()
                .contains("mode")
        );
        assert!(
            parse("X", &TOKYO_NIGHT.replace("#7aa2f7", "rgb(1,2,3)"))
                .unwrap_err()
                .contains("accent")
        );
        assert!(
            parse("X", &TOKYO_NIGHT.replace("muted\t#414868\n", ""))
                .unwrap_err()
                .contains("no muted")
        );
        assert!(parse("X", "accent #7aa2f7").unwrap_err().contains("no tab"));
    }

    #[test]
    fn the_name_file_comes_from_the_script() {
        let source =
            "#!/bin/bash\n\nTHEME_NAME_PATH=\"$HOME/.local/state/omarchy/current/theme.name\"\n";
        assert_eq!(
            name_path(source, "/home/u"),
            Some(PathBuf::from(
                "/home/u/.local/state/omarchy/current/theme.name"
            ))
        );
        assert_eq!(name_path("echo hi", "/home/u"), None);
    }

    #[test]
    fn the_running_session_reads_when_omarchy_is_there() {
        if !detected() {
            return;
        }
        let theme = current().unwrap();
        assert_eq!(theme.colors.len(), KEYS.len());
        assert!(name_file().unwrap().ends_with("theme.name"));
    }
}
