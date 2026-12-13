//! Theme 11 `omarchy`: Omarchy's current palette mapped onto the theme roles (paths and format: docs/omarchy.md).

use std::collections::HashMap;

use nsh_core::element::{Tokens, rgb};

use crate::themes::{GRAPHIC, TEXT, THEMES};

/// The theme roles in Omarchy's palette: (role, key in light themes, key in dark themes).
const ROLES: &[(&str, &str, &str)] = &[
    ("background", "background", "background"),
    ("foreground", "foreground", "foreground"),
    ("card", "dark_background", "lighter_background"),
    ("card-foreground", "foreground", "foreground"),
    ("popover", "dark_background", "lighter_background"),
    ("popover-foreground", "foreground", "foreground"),
    ("primary", "foreground", "foreground"),
    ("primary-foreground", "background", "background"),
    ("secondary", "dark_background", "lighter_background"),
    ("secondary-foreground", "foreground", "foreground"),
    ("muted", "selection", "selection"),
    ("muted-foreground", "dark_foreground", "dark_foreground"),
    ("accent", "accent", "accent"),
    ("accent-foreground", "background", "background"),
    ("destructive", "red", "red"),
    ("border", "foreground", "muted"),
    ("input", "foreground", "muted"),
    ("ring", "accent", "accent"),
    ("chart-1", "accent", "accent"),
    ("chart-2", "foreground", "foreground"),
    ("chart-3", "dark_foreground", "dark_foreground"),
    ("chart-4", "muted", "muted"),
    ("chart-5", "green", "green"),
    ("ely-led-off", "dark_background", "lighter_background"),
    ("ely-inverse", "foreground", "darker_background"),
    ("ely-inverse-foreground", "background", "foreground"),
    ("ely-inverse-accent", "accent", "accent"),
    ("ely-inverse-line", "muted", "lighter_background"),
    ("ely-signal", "green", "green"),
    ("ely-disabled", "muted", "muted"),
    ("ely-hatch", "muted", "muted"),
];

/// A mapped Omarchy theme: its appearance and every role's color.
#[derive(Debug)]
pub struct Mapped {
    /// Whether the Omarchy theme is dark.
    pub dark: bool,
    /// Every role's color, `0xRRGGBB`.
    pub roles: HashMap<&'static str, u32>,
}

/// The `key = "value"` pairs of `colors.toml`, as `omarchy-theme-color` reads them.
pub fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .filter_map(|(key, value)| {
            let key: String = key
                .chars()
                .filter(|c| !matches!(c, '"' | '\'' | ' '))
                .collect();
            if key.is_empty() || key.starts_with('#') {
                return None;
            }
            let value = match value.find(['"', '\'']) {
                Some(open) => value[open + 1..]
                    .split(['"', '\''])
                    .next()
                    .unwrap_or_default(),
                None => value.trim(),
            };
            Some((key, value.to_owned()))
        })
        .collect()
}

/// Maps a parsed palette; `light_file` is whether `light.mode` sits beside it. Errs on a missing color or a contrast it cannot reach.
pub fn map(raw: &HashMap<String, String>, light_file: bool) -> Result<Mapped, String> {
    let colors = resolve(raw)?;
    let dark = dark(raw, light_file, colors["background"]);
    let mut roles: HashMap<&'static str, u32> = ROLES
        .iter()
        .map(|&(role, light, dark_key)| (role, colors[if dark { dark_key } else { light }]))
        .collect();
    fix(&mut roles)?;
    Ok(Mapped { dark, roles })
}

/// Whether the theme is dark: its `mode` or `theme_type`, else no `light.mode` beside it and a background channel sum of at most 382.
fn dark(raw: &HashMap<String, String>, light_file: bool, background: u32) -> bool {
    match raw
        .get("mode")
        .or_else(|| raw.get("theme_type"))
        .map(String::as_str)
    {
        Some(mode) => mode != "light",
        None => !light_file && channels(background).iter().sum::<f64>() * 255.0 <= 382.0,
    }
}

/// The palette's `accent` when it is #rrggbb, whatever else the palette lacks: the fallback's hue.
pub fn accent(raw: &HashMap<String, String>) -> Option<u32> {
    hex("accent", raw.get("accent")?).ok()
}

/// `value` of palette key `name` as `0xRRGGBB`.
fn hex(name: &str, value: &str) -> Result<u32, String> {
    value
        .strip_prefix('#')
        .filter(|digits| digits.len() == 6)
        .and_then(|digits| u32::from_str_radix(digits, 16).ok())
        .ok_or_else(|| format!("`{name}` is `{value}`, not #rrggbb"))
}

/// The palette keys the roles read, with `omarchy-theme-color`'s fallbacks.
fn resolve(raw: &HashMap<String, String>) -> Result<HashMap<&'static str, u32>, String> {
    let get = |keys: &[&str]| {
        keys.iter()
            .find_map(|key| raw.get(*key).filter(|v| !v.is_empty()))
    };
    let mut colors = HashMap::new();
    for (name, keys) in [
        ("background", &["background", "bg", "color0"][..]),
        ("foreground", &["foreground", "fg", "color7"]),
        ("accent", &["accent"]),
        ("red", &["red", "color1"]),
        ("green", &["green", "color2"]),
        (
            "lighter_background",
            &[
                "lighter_background",
                "lighter_bg",
                "color0",
                "background",
                "bg",
            ],
        ),
        (
            "dark_foreground",
            &[
                "dark_foreground",
                "dark_fg",
                "color8",
                "foreground",
                "fg",
                "color7",
            ],
        ),
        (
            "muted",
            &[
                "muted",
                "color8",
                "dark_foreground",
                "dark_fg",
                "foreground",
                "fg",
                "color7",
            ],
        ),
        (
            "selection",
            &[
                "selection",
                "selection_background",
                "color8",
                "color0",
                "background",
                "bg",
            ],
        ),
        ("dark_background", &["dark_background", "dark_bg"]),
        ("darker_background", &["darker_background", "darker_bg"]),
    ] {
        match get(keys) {
            Some(value) => {
                colors.insert(name, hex(name, value)?);
            }
            None if name.starts_with("dark") => {
                let share = if name == "dark_background" { 0.25 } else { 0.5 };
                colors.insert(name, mix(colors["background"], 0x000000, share));
            }
            None => return Err(format!("colors.toml has no `{name}`")),
        }
    }
    Ok(colors)
}

/// The surfaces, which keep Omarchy's colors.
const SURFACES: &[&str] = &["background", "card", "popover", "secondary", "muted"];

/// Moves lightness until every contrast pair holds: the foreground's, or a fill background's when moving the foreground breaks another of its pairs.
fn fix(roles: &mut HashMap<&'static str, u32>) -> Result<(), String> {
    let pairs = || {
        [TEXT, GRAPHIC]
            .into_iter()
            .flat_map(|(pairs, minimum)| pairs.iter().map(move |&(fg, bg)| (fg, bg, minimum)))
    };
    let holds = |roles: &HashMap<&str, u32>, (fg, bg, minimum): (&str, &str, f32)| {
        contrast(roles[fg], roles[bg]) >= minimum
    };
    for _ in 0..64 {
        let Some((fg, bg, minimum)) = pairs().find(|&pair| !holds(roles, pair)) else {
            return Ok(());
        };
        let mut moved = roles.clone();
        moved.insert(fg, adjust(roles[fg], roles[bg], minimum)?);
        let breaks = pairs().any(|pair| {
            (pair.0 == fg || pair.1 == fg) && holds(roles, pair) && !holds(&moved, pair)
        });
        if breaks && !SURFACES.contains(&bg) {
            roles.insert(bg, deepen(roles[bg], roles[fg], minimum)?);
        } else {
            *roles = moved;
        }
    }
    let failing: Vec<String> = pairs()
        .filter(|&pair| !holds(roles, pair))
        .map(|(fg, bg, minimum)| format!("{fg} on {bg} < {minimum}"))
        .collect();
    Err(format!("contrast unreachable: {}", failing.join(", ")))
}

/// The design tokens of `mapped`: the first theme's fonts and radius, its colors in both appearances.
pub fn tokens(mapped: &Mapped) -> Result<Tokens, String> {
    let mut theme = nsh_base::Theme::from_json(THEMES[0].json)
        .map_err(|e| format!("theme `{}`: {e}", THEMES[0].id))?;
    for (role, color) in &mapped.roles {
        theme.set_color(role, rgb(*color).into());
    }
    Ok(theme.into_tokens())
}

/// The built-in theme whose hue is nearest `color`'s.
pub fn nearest(color: u32) -> &'static str {
    let (hue, _, _) = hls(color);
    let distance = |theme_hue: f32| {
        let d = (hue * 360.0 - f64::from(theme_hue)).rem_euclid(360.0);
        d.min(360.0 - d)
    };
    THEMES
        .iter()
        .min_by(|a, b| distance(a.hue).total_cmp(&distance(b.hue)))
        .map_or(THEMES[0].id, |file| file.id)
}

/// `start` mixed toward `end` by `share`, per channel, rounded.
fn mix(start: u32, end: u32, share: f64) -> u32 {
    let (a, b) = (channels(start), channels(end));
    pack([0, 1, 2].map(|i| a[i] * (1.0 - share) + b[i] * share))
}

/// The red, green and blue of `0xRRGGBB`, 0–1.
fn channels(color: u32) -> [f64; 3] {
    [16, 8, 0].map(|shift| f64::from((color >> shift) & 0xFF) / 255.0)
}

/// `0xRRGGBB` of channels 0–1.
fn pack(channels: [f64; 3]) -> u32 {
    channels
        .iter()
        .fold(0, |acc, c| (acc << 8) | (c * 255.0).round() as u32)
}

/// WCAG relative luminance.
fn luminance(color: u32) -> f64 {
    let [r, g, b] = channels(color).map(|c| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast ratio of two colors.
pub fn contrast(a: u32, b: u32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    ((x.max(y) + 0.05) / (x.min(y) + 0.05)) as f32
}

/// `color` with its HSL lightness moved away from `background` until the contrast reaches `minimum` (tools/contrast.py `adjust`).
fn adjust(color: u32, background: u32, minimum: f32) -> Result<u32, String> {
    walk(
        color,
        background,
        minimum,
        if luminance(background) > 0.18 {
            -0.001
        } else {
            0.001
        },
    )
}

/// Fill `color` moved further to its own side of `against`, darker or lighter, until the contrast reaches `minimum`.
fn deepen(color: u32, against: u32, minimum: f32) -> Result<u32, String> {
    walk(
        color,
        against,
        minimum,
        if luminance(color) < luminance(against) {
            -0.001
        } else {
            0.001
        },
    )
}

/// `color` with its HSL lightness stepped by `step` until its contrast on `against` reaches `minimum`.
fn walk(color: u32, against: u32, minimum: f32, step: f64) -> Result<u32, String> {
    let (hue, mut light, sat) = hls(color);
    while (0.0..=1.0).contains(&light) {
        let candidate = pack(rgb_of(hue, light, sat));
        if contrast(candidate, against) >= minimum {
            return Ok(candidate);
        }
        light += step;
    }
    Err(format!(
        "#{color:06X} cannot reach {minimum} on #{against:06X}"
    ))
}

/// Hue, lightness and saturation, 0–1 (Python `colorsys.rgb_to_hls`).
fn hls(color: u32) -> (f64, f64, f64) {
    let [r, g, b] = channels(color);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let light = (max + min) / 2.0;
    if max == min {
        return (0.0, light, 0.0);
    }
    let range = max - min;
    let sat = if light <= 0.5 {
        range / (max + min)
    } else {
        range / (2.0 - max - min)
    };
    let (rc, gc, bc) = ((max - r) / range, (max - g) / range, (max - b) / range);
    let hue = if r == max {
        bc - gc
    } else if g == max {
        2.0 + rc - bc
    } else {
        4.0 + gc - rc
    };
    ((hue / 6.0).rem_euclid(1.0), light, sat)
}

/// Channels of hue, lightness and saturation (Python `colorsys.hls_to_rgb`).
fn rgb_of(hue: f64, light: f64, sat: f64) -> [f64; 3] {
    if sat == 0.0 {
        return [light; 3];
    }
    let m2 = if light <= 0.5 {
        light * (1.0 + sat)
    } else {
        light + sat - light * sat
    };
    let m1 = 2.0 * light - m2;
    let part = |h: f64| {
        let h = h.rem_euclid(1.0);
        if h < 1.0 / 6.0 {
            m1 + (m2 - m1) * h * 6.0
        } else if h < 0.5 {
            m2
        } else if h < 2.0 / 3.0 {
            m1 + (m2 - m1) * (2.0 / 3.0 - h) * 6.0
        } else {
            m1
        }
    };
    [part(hue + 1.0 / 3.0), part(hue), part(hue - 1.0 / 3.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mode_key_then_the_light_file_then_the_background_decide() {
        assert!(!dark(&parse("theme_type = \"light\""), false, 0x000000));
        assert!(dark(&parse("mode = \"dark\""), true, 0xffffff));
        assert!(!dark(&parse(""), true, 0x000000));
        assert!(dark(&parse(""), false, 0x7e7e7e), "channel sum 378");
        assert!(!dark(&parse(""), false, 0x808080), "channel sum 384");
    }
}
