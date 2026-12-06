//! The ten built-in themes (`themes/*.json`, written by `tools/themes/themes.py`) and their contrast floors.

use std::sync::LazyLock;
#[cfg(target_os = "linux")]
use std::sync::Mutex;

use nsh_base::Theme;
use nsh_core::{prelude::*, storage::Storage};

use crate::omarchy;

/// Theme id and theme file, in the gallery's order; the first is the default.
pub const THEMES: [(&str, &str); 10] = [
    ("graphite", include_str!("../../themes/graphite.json")),
    ("paper", include_str!("../../themes/paper.json")),
    ("slate", include_str!("../../themes/slate.json")),
    ("moss", include_str!("../../themes/moss.json")),
    ("ochre", include_str!("../../themes/ochre.json")),
    ("rust", include_str!("../../themes/rust.json")),
    ("iris", include_str!("../../themes/iris.json")),
    ("signal", include_str!("../../themes/signal.json")),
    ("carbon", include_str!("../../themes/carbon.json")),
    ("rose", include_str!("../../themes/rose.json")),
];

/// Text on its ground: 4.5:1.
pub const TEXT: [(&str, &str); 18] = [
    ("foreground", "background"),
    ("card-foreground", "card"),
    ("popover-foreground", "popover"),
    ("muted-foreground", "background"),
    ("muted-foreground", "muted"),
    ("secondary-foreground", "secondary"),
    ("accent-foreground", "accent"),
    ("primary-foreground", "primary"),
    ("destructive", "background"),
    ("sidebar-foreground", "sidebar"),
    ("sidebar-primary-foreground", "sidebar-primary"),
    ("sidebar-accent-foreground", "sidebar-accent"),
    ("primary", "background"),
    ("foreground", "muted"),
    ("foreground", "accent"),
    ("foreground", "secondary"),
    ("foreground", "popover"),
    ("muted-foreground", "popover"),
];

/// Lines, control edges, marks and chart series on the ground: 3:1.
pub const GRAPHICS: [(&str, &str); 16] = [
    ("border", "background"),
    ("input", "background"),
    ("ring", "background"),
    ("chart-1", "background"),
    ("chart-2", "background"),
    ("chart-3", "background"),
    ("chart-4", "background"),
    ("chart-5", "background"),
    ("sidebar-border", "sidebar"),
    ("sidebar-ring", "sidebar"),
    ("border", "muted"),
    ("primary", "muted"),
    ("ring", "muted"),
    ("primary", "accent"),
    ("border", "popover"),
    ("primary", "popover"),
];

/// The parsed themes, in [`THEMES`] order; a theme file NSH cannot read stops the app at its first use.
static PARSED: LazyLock<Vec<(&'static str, Theme)>> = LazyLock::new(|| {
    THEMES
        .iter()
        .map(|(id, json)| {
            (
                *id,
                Theme::from_json(json).unwrap_or_else(|e| panic!("theme {id}: {e}")),
            )
        })
        .collect()
});

/// The dynamic theme Omarchy's palette makes on Linux (A49).
pub const OMARCHY: &str = "omarchy";

/// The `omarchy` theme last read, for its accent; `Themes.set("omarchy")` reads it again.
#[cfg(target_os = "linux")]
static OMARCHY_THEME: Mutex<Option<Theme>> = Mutex::new(None);

/// Where the chosen theme is kept, so every app restores it and choosing a built-in theme keeps following off.
const SAVED: &str = "ely-nsh.theme";

/// How long one wait on Omarchy's switches lasts; the watch ends within it once its engine ends.
#[cfg(target_os = "linux")]
const POLL: std::time::Duration = std::time::Duration::from_millis(250);

/// This engine's theme (NSH `global`, one per engine); Omarchy's session and theme are the process's.
#[derive(Default, Clone)]
struct Current {
    /// The theme last set; Omarchy's switches redraw the app only while it is `omarchy`.
    id: String,
    /// Counts selections; an Omarchy read started before a later one is not drawn.
    generation: u64,
}

fn current_id() -> String {
    global::<Current>().with_untracked(|c| c.id.clone())
}

#[cfg(target_os = "linux")]
fn generation() -> u64 {
    global::<Current>().with_untracked(|c| c.generation)
}

/// The built-in themes, for TSX: `import { Themes } from "ely-nsh"`.
#[module]
pub struct Themes;

#[module]
impl Themes {
    /// The theme ids, the default first: `omarchy` leads in an Omarchy session.
    pub fn ids() -> Vec<String> {
        let built = THEMES.iter().map(|(id, _)| (*id).to_owned());
        let dynamic = omarchy::detected().then(|| OMARCHY.to_owned());
        dynamic.into_iter().chain(built).collect()
    }

    /// The current theme's id; empty until one is set or restored.
    pub async fn current() -> String {
        current_id()
    }

    /// Each theme's accent as `#rrggbb`, light or dark, in `ids()` order; Omarchy's is read off the engine thread.
    pub async fn accents(dark: bool) -> Result<Vec<String>, String> {
        let mut out = Vec::new();
        #[cfg(target_os = "linux")]
        if omarchy::detected() {
            out.push(accent(&omarchy_theme().await?, dark));
        }
        out.extend(built_accents(dark));
        Ok(out)
    }

    /// Every contrast floor as `"<front> <back> <ratio>"`: text pairs at 4.5, graphics at 3.
    pub fn floors() -> Vec<String> {
        let text = TEXT.iter().map(|p| (p, TEXT_FLOOR));
        let graphics = GRAPHICS.iter().map(|p| (p, GRAPHICS_FLOOR));
        text.chain(graphics)
            .map(|((front, back), floor)| format!("{front} {back} {floor}"))
            .collect()
    }

    /// Draws the app with theme `id` and keeps it for the next start: bindings that read tokens update in place, no component is rebuilt.
    /// While `omarchy` is the theme, Omarchy decides light or dark: apps leave `setColorScheme` alone; leaving it returns to the system's.
    /// Choosing a built-in theme turns Omarchy following off; choosing `omarchy` turns it back on.
    // A task: NSH runs it inside the reactive runtime that `set_tokens` needs; a plain call has none.
    pub async fn set(id: String) -> Result<(), String> {
        if !apply(&id).await? {
            log::info!("ely-nsh: theme {id} superseded; not saved");
            return Ok(());
        }
        Storage::set_item(SAVED, id.as_str()).map_err(|e| format!("saving theme {id}: {e:?}"))
    }
}

/// Draws `id`; `false` when a later selection superseded it before it was drawn.
async fn apply(id: &str) -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    if id == OMARCHY && omarchy::detected() {
        let generation = select(id);
        return set_omarchy(generation).await;
    }
    let theme = theme(id)?;
    let left_omarchy = current_id() == OMARCHY;
    select(id);
    log::info!("ely-nsh: theme {id}");
    set_tokens(theme.into_tokens());
    if left_omarchy {
        set_color_scheme(nsh_core::platform::Appearance::System);
    }
    Ok(true)
}

/// Makes `id` this engine's theme; returns the generation an Omarchy read must still match to be drawn.
fn select(id: &str) -> u64 {
    let state = global::<Current>();
    state.update(|c| {
        c.id = id.to_owned();
        c.generation += 1;
    });
    state.with_untracked(|c| c.generation)
}

/// Each engine's setup (`Registry::setup`): a task restores the saved theme; in an Omarchy session, with none saved or `omarchy` saved, it follows Omarchy.
// NSH runs setups before the app's storage is installed, so the storage is read in the task, which runs once the engine does.
pub fn setup() {
    spawn(async move {
        let saved = Storage::get_item(SAVED);
        let follow = omarchy::detected() && saved.as_deref().is_none_or(|id| id == OMARCHY);
        if let Some(id) = saved.as_deref().filter(|_| !follow) {
            match theme(id) {
                Ok(theme) => {
                    select(id);
                    set_tokens(theme.into_tokens());
                    log::info!("ely-nsh: theme {id} (saved)");
                }
                Err(e) => log::error!("ely-nsh: saved theme not restored: {e}"),
            }
        }
        #[cfg(target_os = "linux")]
        if omarchy::detected() {
            let first = follow.then(|| select(OMARCHY));
            let e = follow_omarchy(first).await;
            log::error!("ely-nsh: following omarchy stopped: {e}");
        }
    });
}

/// Waits on inotify off the engine thread; each finished switch reads and draws the new theme while `omarchy` is this engine's theme. Returns only its error.
#[cfg(target_os = "linux")]
async fn follow_omarchy(first: Option<u64>) -> String {
    match watch_omarchy(first).await {
        Ok(never) => match never {},
        Err(e) => e,
    }
}

#[cfg(target_os = "linux")]
async fn watch_omarchy(first: Option<u64>) -> Result<std::convert::Infallible, String> {
    // Watching starts before the first read, so a switch during that read is seen; finding the name file reads the script, off the engine thread.
    let mut watch = blocking(omarchy::Watch::new)
        .await
        .map_err(|e| format!("omarchy watch: {e}"))??;
    if let Some(generation) = first
        && let Err(e) = set_omarchy(generation).await
    {
        log::error!("ely-nsh: omarchy theme not drawn: {e}");
    }
    loop {
        let (back, seen) = blocking(move || {
            let seen = watch.wait_for(POLL);
            (watch, seen)
        })
        .await
        .map_err(|e| format!("omarchy watch: {e}"))?;
        watch = back;
        if !seen? {
            continue;
        }
        let start = std::time::Instant::now();
        if current_id() != OMARCHY {
            log::info!("ely-nsh: omarchy switched; not followed");
            continue;
        }
        if set_omarchy(generation()).await? {
            log::info!(
                "ely-nsh: omarchy switch drawn in {} ms",
                start.elapsed().as_millis()
            );
        }
    }
}

/// Reads Omarchy's theme off the engine thread and draws it in its mode, unless a selection came after `generation`.
#[cfg(target_os = "linux")]
async fn set_omarchy(generation: u64) -> Result<bool, String> {
    use nsh_core::platform::Appearance;

    let (theme, dark) = blocking(read_omarchy)
        .await
        .map_err(|e| format!("omarchy read: {e}"))?;
    *OMARCHY_THEME.lock().expect("omarchy theme lock") = Some(theme.clone());
    if self::generation() != generation {
        log::info!("ely-nsh: omarchy read superseded by a later theme");
        return Ok(false);
    }
    set_tokens(theme.into_tokens());
    set_color_scheme(match dark {
        Some(true) => Appearance::Dark,
        Some(false) => Appearance::Light,
        None => Appearance::System,
    });
    Ok(true)
}

/// Omarchy's theme mapped, or, when it cannot be read or mapped, the nearest built-in theme (logged as an error).
#[cfg(target_os = "linux")]
fn read_omarchy() -> (Theme, Option<bool>) {
    let mapped = omarchy::current().and_then(|o| super::omarchy::theme(&o).map(|t| (t, o.dark)));
    match mapped {
        Ok((theme, dark)) => (theme, Some(dark)),
        Err(e) => {
            let (accent, dark) = omarchy::hint();
            let id = super::omarchy::nearest(accent, dark);
            log::error!("ely-nsh: omarchy theme unreadable ({e}); nearest built-in theme {id}");
            (theme(id).expect("a built-in theme"), dark)
        }
    }
}

/// The `omarchy` theme last drawn or read; the first read runs on a blocking thread.
#[cfg(target_os = "linux")]
async fn omarchy_theme() -> Result<Theme, String> {
    if let Some(theme) = OMARCHY_THEME.lock().expect("omarchy theme lock").clone() {
        return Ok(theme);
    }
    let (theme, _) = blocking(read_omarchy)
        .await
        .map_err(|e| format!("omarchy read: {e}"))?;
    *OMARCHY_THEME.lock().expect("omarchy theme lock") = Some(theme.clone());
    Ok(theme)
}

fn built_accents(dark: bool) -> impl Iterator<Item = String> {
    PARSED.iter().map(move |(_, t)| accent(t, dark))
}

fn accent(theme: &Theme, dark: bool) -> String {
    hex(if dark {
        theme.primary.dark
    } else {
        theme.primary.light
    })
}

/// Theme `id`, or an error naming the ids there are.
fn theme(id: &str) -> Result<Theme, String> {
    PARSED
        .iter()
        .find(|(t, _)| *t == id)
        .map(|(_, t)| t.clone())
        .ok_or_else(|| format!("no theme {id}: one of {}", Themes::ids().join(", ")))
}

fn hex(color: Hsla) -> String {
    let c = color.to_rgb();
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{:02x}{:02x}{:02x}", byte(c.r), byte(c.g), byte(c.b))
}

pub const TEXT_FLOOR: f32 = 4.5;
pub const GRAPHICS_FLOOR: f32 = 3.0;

/// Every pair of `theme` under its floor in either appearance: (front, back, dark, ratio).
pub fn failures(theme: &Theme) -> Vec<(&'static str, &'static str, bool, f32)> {
    let pairs = TEXT
        .iter()
        .map(|p| (*p, TEXT_FLOOR))
        .chain(GRAPHICS.iter().map(|p| (*p, GRAPHICS_FLOOR)));
    let mut out = Vec::new();
    for ((front, back), floor) in pairs {
        let (Some(f), Some(b)) = (theme.color(front), theme.color(back)) else {
            out.push((front, back, false, 0.0));
            continue;
        };
        for (dark, (f, b)) in [(false, (f.light, b.light)), (true, (f.dark, b.dark))] {
            let ratio = f.contrast_ratio(b);
            if ratio < floor {
                out.push((front, back, dark, ratio));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_parses_and_meets_its_contrast_floors() {
        for (id, json) in THEMES {
            let theme = Theme::from_json(json).unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(failures(&theme), [], "{id}");
            assert_eq!(theme.font("font-sans").as_deref(), Some("Geist"), "{id}");
            assert_eq!(
                theme.font("font-mono").as_deref(),
                Some("Geist Mono"),
                "{id}"
            );
        }
    }

    #[test]
    fn grounds_are_monochrome_and_radius_stays_on_the_grid() {
        for (id, json) in THEMES {
            let theme = Theme::from_json(json).unwrap();
            for name in ["background", "muted", "border", "foreground"] {
                let c = theme.color(name).unwrap();
                for rgb in [c.light.to_rgb(), c.dark.to_rgb()] {
                    let spread = rgb.r.max(rgb.g).max(rgb.b) - rgb.r.min(rgb.g).min(rgb.b);
                    assert!(
                        spread < 0.05,
                        "{id}: {name} is not a neutral ground ({spread})"
                    );
                }
            }
            let radius = theme.number("radius").unwrap();
            assert!(
                radius <= 8.0 && radius % 4.0 == 0.0,
                "{id}: radius {radius}"
            );
        }
    }

    #[test]
    fn the_module_lists_every_theme_and_refuses_an_unknown_one() {
        let dynamic = usize::from(omarchy::detected());
        assert_eq!(Themes::ids().len(), 10 + dynamic);
        assert_eq!(Themes::ids()[dynamic], "graphite");
        let light: Vec<_> = built_accents(false).collect();
        assert_eq!(light.len(), 10);
        assert!(light.iter().all(|a| a.len() == 7 && a.starts_with('#')));
        assert_ne!(light, built_accents(true).collect::<Vec<_>>());
        assert!(Themes::floors().contains(&"foreground background 4.5".to_owned()));
        assert_eq!(Themes::floors().len(), TEXT.len() + GRAPHICS.len());
        assert!(theme("neon").unwrap_err().contains("no theme neon"));
        assert!(theme("moss").is_ok());
    }

    #[test]
    fn every_chromatic_token_is_the_one_accent() {
        for (id, json) in THEMES {
            let theme = Theme::from_json(json).unwrap();
            for (name, color) in theme.tokens().colors() {
                let same = color == theme.primary;
                for rgb in [color.light.to_rgb(), color.dark.to_rgb()] {
                    let spread = rgb.r.max(rgb.g).max(rgb.b) - rgb.r.min(rgb.g).min(rgb.b);
                    assert!(same || spread < 0.05, "{id}: {name} is a second accent");
                }
            }
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn an_unreadable_omarchy_falls_back_to_a_built_in_theme() {
        if omarchy::detected() {
            return;
        }
        let (fallback, dark) = read_omarchy();
        assert_eq!(fallback.primary, theme("graphite").unwrap().primary);
        assert_eq!(dark, None);
    }

    #[test]
    fn a_failing_pair_is_reported() {
        let theme = Theme::from_json(
            r##"{ "cssVars": { "light": { "foreground": "#777", "background": "#888" } } }"##,
        )
        .unwrap();
        assert!(failures(&theme).iter().any(|f| f.0 == "foreground" && !f.2));
    }
}
