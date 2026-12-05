//! The ten built-in themes (`themes/*.json`, written by `tools/themes/themes.py`) and their contrast floors.

use std::sync::{
    LazyLock, Mutex,
    atomic::{AtomicU64, Ordering},
};

use nsh_base::Theme;
use nsh_core::prelude::*;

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
pub const TEXT: [(&str, &str); 13] = [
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
];

/// Lines, control edges, marks and chart series on the ground: 3:1.
pub const GRAPHICS: [(&str, &str); 11] = [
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

/// The theme last set; Omarchy's switches redraw the app only while it is `omarchy`.
static CURRENT: Mutex<String> = Mutex::new(String::new());

/// Counts `set` calls; an Omarchy read started before a later `set` is not drawn.
static GENERATION: AtomicU64 = AtomicU64::new(0);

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

    /// Draws the app with theme `id`: bindings that read tokens update in place, no component is rebuilt.
    /// While `omarchy` is the theme, Omarchy decides light or dark: apps leave `setColorScheme` alone; leaving it returns to the system's.
    // A task: NSH runs it inside the reactive runtime that `set_tokens` needs; a plain call has none.
    // Choosing a built-in theme turns Omarchy following off; choosing `omarchy` turns it back on.
    pub async fn set(id: String) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        if id == OMARCHY && omarchy::detected() {
            let generation = select(&id);
            return set_omarchy(generation).await.map(|_| ());
        }
        let theme = theme(&id)?;
        let left_omarchy = *CURRENT.lock().expect("current theme lock") == OMARCHY;
        select(&id);
        log::info!("ely-nsh: theme {id}");
        set_tokens(theme.into_tokens());
        if left_omarchy {
            set_color_scheme(nsh_core::platform::Appearance::System);
        }
        Ok(())
    }
}

/// Makes `id` the current theme; returns the generation an Omarchy read must still match to be drawn.
fn select(id: &str) -> u64 {
    CURRENT
        .lock()
        .expect("current theme lock")
        .replace_range(.., id);
    GENERATION.fetch_add(1, Ordering::SeqCst) + 1
}

/// Each engine's setup (`Registry::setup`): in an Omarchy session every app starts on `omarchy` and follows its switches.
pub fn setup() {
    #[cfg(target_os = "linux")]
    if omarchy::detected() {
        let generation = select(OMARCHY);
        spawn(async move {
            if let Err(e) = set_omarchy(generation).await {
                log::error!("ely-nsh: omarchy theme not drawn: {e}");
            }
            let e = follow_omarchy().await;
            log::error!("ely-nsh: following omarchy stopped: {e}");
        });
    }
}

/// Waits on inotify off the engine thread; each finished switch reads and draws the new theme. Returns only its error.
#[cfg(target_os = "linux")]
async fn follow_omarchy() -> String {
    match watch_omarchy().await {
        Ok(never) => match never {},
        Err(e) => e,
    }
}

#[cfg(target_os = "linux")]
async fn watch_omarchy() -> Result<std::convert::Infallible, String> {
    let mut watch = omarchy::Watch::new()?;
    loop {
        let (back, seen) = blocking(move || {
            let seen = watch.wait();
            (watch, seen)
        })
        .await
        .map_err(|e| format!("omarchy watch: {e}"))?;
        watch = back;
        seen?;
        let start = std::time::Instant::now();
        if *CURRENT.lock().expect("current theme lock") != OMARCHY {
            log::info!("ely-nsh: omarchy switched; not followed");
            continue;
        }
        if set_omarchy(GENERATION.load(Ordering::SeqCst)).await? {
            log::info!(
                "ely-nsh: omarchy switch drawn in {} ms",
                start.elapsed().as_millis()
            );
        }
    }
}

/// Reads Omarchy's theme off the engine thread and draws it in its mode, unless a `set` came after `generation`.
#[cfg(target_os = "linux")]
async fn set_omarchy(generation: u64) -> Result<bool, String> {
    use nsh_core::platform::Appearance;

    let (theme, dark) = blocking(read_omarchy)
        .await
        .map_err(|e| format!("omarchy read: {e}"))?;
    *OMARCHY_THEME.lock().expect("omarchy theme lock") = Some(theme.clone());
    if GENERATION.load(Ordering::SeqCst) != generation {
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
    fn an_unknown_id_keeps_the_current_theme_and_each_set_supersedes_earlier_reads() {
        let first = select(OMARCHY);
        let set = std::pin::pin!(Themes::set("neon".to_owned()));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(matches!(set.poll(&mut cx), std::task::Poll::Ready(Err(_))));
        assert_eq!(*CURRENT.lock().unwrap(), OMARCHY);
        assert_eq!(GENERATION.load(Ordering::SeqCst), first);
        assert!(select("paper") > first);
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
