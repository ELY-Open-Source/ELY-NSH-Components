//! Following Omarchy: inotify on its state directory, and the opt-in theme-set hook (docs/omarchy.md).

use std::{
    cell::RefCell,
    ffi::OsStr,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::SystemTime,
};

use inotify::{Inotify, WatchDescriptor, WatchMask, Watches};
use nsh_core::element::{Appearance, CallCx, blocking, global, set_color_scheme, set_tokens};

use crate::{omarchy, themes::THEMES};

/// The file `omarchy-theme-set` writes last, after the new theme is in place.
const NAME: &str = "theme.name";
/// What the hook writes, under `$XDG_RUNTIME_DIR`.
const SIGNAL: &str = "ely-nsh-ui/theme-set";
/// The hook, added to `~/.config/omarchy/hooks/theme-set.d/` beside the user's own.
const HOOK: &str = "90-ely-nsh-ui";
/// The hook's script: it writes the theme slug where the watch sees it.
const SCRIPT: &str = "#!/bin/bash\n# Added by ELY NSH UI's theme-set hook setting; turning the setting off deletes this file.\nd=\"${XDG_RUNTIME_DIR:-/run/user/$(id -u)}/ely-nsh-ui\"\nmkdir -p \"$d\" && printf '%s\\n' \"$1\" > \"$d/theme-set\"\n";

/// A running watch: its watches, and the flag that ends its task.
struct Watch {
    watches: Watches,
    descriptors: Vec<WatchDescriptor>,
    stopped: Arc<AtomicBool>,
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

/// True while light/dark is the one Omarchy's theme set.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
struct Forced(bool);

/// Gives light/dark back to the system when following Omarchy set it.
pub(crate) fn release() {
    let forced = global::<Forced>();
    if forced.get().0 {
        forced.set(Forced(false));
        set_color_scheme(Appearance::System);
    }
}

/// Omarchy's state directory `~/.local/state/omarchy/current`, when this is Omarchy.
fn state_dir() -> Option<PathBuf> {
    let dir = Path::new(&std::env::var_os("HOME")?).join(".local/state/omarchy/current");
    dir.is_dir().then_some(dir)
}

/// Applies Omarchy's current theme from state directory `dir`; on a failure logs it and applies the nearest built-in theme.
fn apply_current(dir: &Path) -> Result<(), String> {
    let theme = dir.join("theme");
    let read = std::fs::read_to_string(theme.join("colors.toml"))
        .map_err(|e| format!("{}: {e}", theme.join("colors.toml").display()))
        .map(|text| omarchy::parse(&text));
    let mapped = read
        .as_ref()
        .map_err(Clone::clone)
        .and_then(|raw| omarchy::map(raw, theme.join("light.mode").is_file()));
    let slug = std::fs::read_to_string(dir.join("theme.name")).unwrap_or_default();
    match mapped.and_then(|mapped| Ok((omarchy::tokens(&mapped)?, mapped.dark))) {
        Ok((tokens, dark)) => {
            crate::motion::restyle(|| {
                set_tokens(tokens);
                global::<Forced>().set(Forced(true));
                set_color_scheme(if dark {
                    Appearance::Dark
                } else {
                    Appearance::Light
                });
            });
            log::info!(target: "ely::theme", "omarchy {} {}", slug.trim(), if dark { "dark" } else { "light" });
            Ok(())
        }
        Err(e) => {
            let accent = read.ok().and_then(|raw| omarchy::accent(&raw));
            let id = accent.map_or(THEMES[0].id, omarchy::nearest);
            log::error!(target: "ely::theme", "omarchy {}: {e}; falls back to {id}", slug.trim());
            crate::theme::apply(id)
        }
    }
}

/// Starts following (or stops, `on` false); false when this is not Omarchy.
pub(crate) fn follow(on: bool, cx: CallCx<'_>) -> Result<bool, String> {
    stop();
    let Some(dir) = state_dir() else {
        return Ok(false);
    };
    if !on {
        return Ok(true);
    }
    let inotify = Inotify::init().map_err(|e| format!("inotify: {e}"))?;
    let mut watches = inotify.watches();
    let mut descriptors = vec![
        watches
            .add(&dir, WatchMask::CLOSE_WRITE | WatchMask::MOVED_TO)
            .map_err(|e| format!("watch {}: {e}", dir.display()))?,
    ];
    let signal = signal()?;
    let signal_dir = signal.parent().expect("the signal has a directory");
    std::fs::create_dir_all(signal_dir).map_err(|e| format!("{}: {e}", signal_dir.display()))?;
    descriptors.push(
        watches
            .add(signal_dir, WatchMask::CLOSE_WRITE)
            .map_err(|e| format!("watch {}: {e}", signal_dir.display()))?,
    );
    let stopped = Arc::new(AtomicBool::new(false));
    WATCH.with(|watch| {
        watch.replace(Some(Watch {
            watches,
            descriptors,
            stopped: stopped.clone(),
        }))
    });
    log::info!(target: "ely::theme", "omarchy follow {}", dir.display());
    cx.start(run(inotify, dir, stopped));
    Ok(true)
}

/// Applies the current theme, then reads the watch's events until it stops, applying the theme on each switch.
async fn run(mut inotify: Inotify, dir: PathBuf, stopped: Arc<AtomicBool>) {
    if let Err(e) = apply_current(&dir) {
        log::error!(target: "ely::theme", "omarchy apply: {e}");
    }
    loop {
        let read = blocking(move || {
            let mut buffer = [0; 4096];
            let switched = inotify.read_events_blocking(&mut buffer).map(|mut events| {
                events.any(|event| {
                    event.name.is_some_and(|name| {
                        name == OsStr::new(NAME) || Path::new(SIGNAL).ends_with(name)
                    })
                })
            });
            (inotify, switched)
        })
        .await;
        let (back, switched) = match read {
            Ok(read) => read,
            Err(e) => return log::error!(target: "ely::theme", "omarchy watch task: {e}"),
        };
        inotify = back;
        if stopped.load(Ordering::Acquire) {
            return log::info!(target: "ely::theme", "omarchy follow stopped");
        }
        match switched {
            Ok(false) => {}
            Ok(true) => {
                if let Err(e) = apply_current(&dir) {
                    log::error!(target: "ely::theme", "omarchy apply: {e}");
                }
                log::info!(target: "ely::theme", "omarchy applied {} ms after {NAME}", since(&dir.join(NAME)));
            }
            Err(e) => return log::error!(target: "ely::theme", "omarchy watch: {e}"),
        }
    }
}

/// Ends the running watch: removing its watches wakes its read.
fn stop() {
    if let Some(mut watch) = WATCH.with(RefCell::take) {
        watch.stopped.store(true, Ordering::Release);
        for descriptor in watch.descriptors {
            if let Err(e) = watch.watches.remove(descriptor) {
                log::error!(target: "ely::theme", "omarchy unwatch: {e}");
            }
        }
    }
}

/// Milliseconds since `path` was last written.
fn since(path: &Path) -> u128 {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .map_or(0, |elapsed| elapsed.as_millis())
}

/// The file the hook writes.
fn signal() -> Result<PathBuf, String> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").ok_or("XDG_RUNTIME_DIR is not set")?;
    Ok(Path::new(&runtime).join(SIGNAL))
}

/// Adds the theme-set hook (or removes it, `on` false); false when this is not Omarchy.
pub(crate) fn hook(on: bool) -> Result<bool, String> {
    if state_dir().is_none() {
        return Ok(false);
    }
    let home = std::env::var_os("HOME").ok_or("HOME is not set")?;
    let dir = Path::new(&home).join(".config/omarchy/hooks/theme-set.d");
    let path = dir.join(HOOK);
    let done = if on {
        std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, SCRIPT))
    } else if path.exists() {
        std::fs::remove_file(&path)
    } else {
        Ok(())
    };
    done.map_err(|e| format!("{}: {e}", path.display()))?;
    log::info!(target: "ely::theme", "omarchy hook {} {}", if on { "added" } else { "removed" }, path.display());
    Ok(true)
}
