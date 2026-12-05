//! The ten built-in themes (`themes/*.json`, written by `tools/themes/themes.py`) and their contrast floors.

use std::sync::LazyLock;

use nsh_base::Theme;
use nsh_core::prelude::*;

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

/// The built-in themes, for TSX: `import { Themes } from "ely-nsh"`.
#[module]
pub struct Themes;

#[module]
impl Themes {
    /// The theme ids, the default first.
    pub fn ids() -> Vec<String> {
        THEMES.iter().map(|(id, _)| (*id).to_owned()).collect()
    }

    /// Each theme's accent as `#rrggbb`, light or dark, in `ids()` order.
    pub fn accents(dark: bool) -> Vec<String> {
        PARSED
            .iter()
            .map(|(_, t)| {
                hex(if dark {
                    t.primary.dark
                } else {
                    t.primary.light
                })
            })
            .collect()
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
    // A task: NSH runs it inside the reactive runtime that `set_tokens` needs; a plain call has none.
    pub async fn set(id: String) -> Result<(), String> {
        let theme = theme(&id)?;
        log::info!("ely-nsh: theme {id}");
        set_tokens(theme.into_tokens());
        Ok(())
    }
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
        assert_eq!(Themes::ids().len(), 10);
        assert_eq!(Themes::ids()[0], "graphite");
        assert!(
            Themes::accents(false)
                .iter()
                .all(|a| a.len() == 7 && a.starts_with('#'))
        );
        assert_ne!(Themes::accents(false), Themes::accents(true));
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

    #[test]
    fn a_failing_pair_is_reported() {
        let theme = Theme::from_json(
            r##"{ "cssVars": { "light": { "foreground": "#777", "background": "#888" } } }"##,
        )
        .unwrap();
        assert!(failures(&theme).iter().any(|f| f.0 == "foreground" && !f.2));
    }
}
