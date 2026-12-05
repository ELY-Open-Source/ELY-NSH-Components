//! The dynamic `omarchy` theme: Omarchy's palette on the built-in token roles, lightness moved until every floor holds (A49).

use std::collections::BTreeMap;

use nsh_base::Theme;

use super::themes::{GRAPHICS, GRAPHICS_FLOOR, TEXT, TEXT_FLOOR, THEMES, failures};
use crate::omarchy::OmarchyTheme;

/// A color as OKLCH lightness, chroma and hue (degrees).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lch(pub f32, pub f32, pub f32);

/// Lightness moves this far per step while a pair misses its floor.
const STEP: f32 = 0.005;
const PASSES: usize = 8;

/// The theme NSH draws for `omarchy`: both appearances carry the mapped palette, so only the mode decides `dark:`.
pub fn theme(omarchy: &OmarchyTheme) -> Result<Theme, String> {
    let mut tokens = roles(omarchy);
    meet_floors(&mut tokens)?;
    let theme =
        Theme::from_json(&theme_json(&tokens)).map_err(|e| format!("omarchy theme: {e}"))?;
    let missed = failures(&theme);
    if !missed.is_empty() {
        return Err(format!("omarchy theme still misses floors: {missed:?}"));
    }
    Ok(theme)
}

/// The built-in theme nearest to what Omarchy shows: the same mode, then the nearest accent hue.
pub fn nearest(accent: Option<[u8; 3]>, dark: Option<bool>) -> &'static str {
    let Some(accent) = accent else {
        return THEMES[0].0;
    };
    let hue = lch(accent).2;
    let built: Vec<(&'static str, f32)> = THEMES
        .iter()
        .map(|(id, json)| {
            let t = Theme::from_json(json).unwrap_or_else(|e| panic!("theme {id}: {e}"));
            let c = if dark == Some(true) {
                t.primary.dark
            } else {
                t.primary.light
            }
            .to_rgb();
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            (*id, lch([byte(c.r), byte(c.g), byte(c.b)]).2)
        })
        .collect();
    let distance = |h: f32| {
        let d = (h - hue).abs() % 360.0;
        d.min(360.0 - d)
    };
    built
        .iter()
        .min_by(|a, b| distance(a.1).total_cmp(&distance(b.1)))
        .map(|(id, _)| *id)
        .unwrap_or(THEMES[0].0)
}

/// Omarchy's keys on the token roles the built-in themes use (`tools/themes/themes.py`).
fn roles(o: &OmarchyTheme) -> BTreeMap<String, Lch> {
    let c = |key: &str| lch(o.colors[key]);
    let (ground, text, accent) = (c("background"), c("foreground"), c("accent"));
    let (surface, quiet, line, hover) = (
        c("lighter_background"),
        c("dark_foreground"),
        c("muted"),
        c("selection"),
    );
    let mut t: BTreeMap<String, Lch> = BTreeMap::new();
    let mut put = |names: &[&str], color: Lch| {
        for name in names {
            t.insert((*name).to_owned(), color);
        }
    };
    put(&["background", "card", "popover", "sidebar"], ground);
    put(
        &[
            "foreground",
            "card-foreground",
            "popover-foreground",
            "secondary-foreground",
            "accent-foreground",
            "sidebar-foreground",
            "sidebar-accent-foreground",
        ],
        text,
    );
    put(&["muted", "secondary"], surface);
    put(&["accent", "sidebar-accent"], hover);
    put(&["muted-foreground"], quiet);
    put(&["border", "input", "sidebar-border"], line);
    // One accent: errors and destructive actions are marked with it too.
    put(
        &[
            "primary",
            "ring",
            "chart-1",
            "destructive",
            "sidebar-primary",
            "sidebar-ring",
        ],
        accent,
    );
    put(
        &["primary-foreground", "sidebar-primary-foreground"],
        ground,
    );
    for (i, share) in [0.15, 0.3, 0.45, 0.6].iter().enumerate() {
        let l = text.0 + (ground.0 - text.0) * share;
        put(
            &[format!("chart-{}", i + 2).as_str()],
            Lch(l, text.1, text.2),
        );
    }
    t
}

/// Sets each failing front to the nearest lightness that holds its floor, hue kept and chroma lowered only to stay in sRGB.
pub fn meet_floors(tokens: &mut BTreeMap<String, Lch>) -> Result<(), String> {
    let pairs = TEXT
        .iter()
        .map(|p| (*p, TEXT_FLOOR))
        .chain(GRAPHICS.iter().map(|p| (*p, GRAPHICS_FLOOR)));
    let pairs: Vec<_> = pairs.collect();
    for _ in 0..PASSES {
        let mut moved = false;
        for ((front, back), floor) in &pairs {
            let back = tokens[*back];
            let color = tokens.get_mut(*front).expect("every floor token is mapped");
            // Past the floor by a hair, so rounding to hex in NSH cannot drop it under.
            let holds = |c: Lch| ratio(c, back) >= floor + 0.02;
            if holds(*color) {
                continue;
            }
            let steps = (1.0 / STEP).round() as usize;
            let nearest = (0..=steps)
                .map(|i| in_gamut(Lch(i as f32 * STEP, color.1, color.2)))
                .filter(|c| holds(*c))
                .min_by(|a, b| (a.0 - color.0).abs().total_cmp(&(b.0 - color.0).abs()))
                .ok_or_else(|| format!("{front} cannot reach {floor}:1 on {back:?}"))?;
            *color = nearest;
            moved = true;
        }
        if !moved {
            return Ok(());
        }
    }
    Err("the omarchy palette does not settle".to_owned())
}

/// sRGB to OKLCH.
pub fn lch([r, g, b]: [u8; 3]) -> Lch {
    let lin = |c: u8| {
        let s = f32::from(c) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    let (r, g, b) = (lin(r), lin(g), lin(b));
    let l = (0.412_221_46 * r + 0.536_332_5 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    let lightness = 0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s;
    let a = 1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s;
    let bb = 0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s;
    Lch(
        lightness,
        (a * a + bb * bb).sqrt(),
        bb.atan2(a).to_degrees().rem_euclid(360.0),
    )
}

/// `color` with its chroma lowered until it is inside sRGB: clipping would move its hue.
fn in_gamut(color: Lch) -> Lch {
    let inside = |c: f32| {
        unclipped(Lch(color.0, c, color.2))
            .iter()
            .all(|v| (-1e-4..=1.0001).contains(v))
    };
    if inside(color.1) {
        return color;
    }
    let (mut low, mut high) = (0.0, color.1);
    for _ in 0..24 {
        let mid = (low + high) / 2.0;
        if inside(mid) {
            low = mid;
        } else {
            high = mid;
        }
    }
    Lch(color.0, low, color.2)
}

/// OKLCH to linear sRGB, clipped to the gamut.
fn linear(color: Lch) -> [f32; 3] {
    unclipped(color).map(|v| v.clamp(0.0, 1.0))
}

fn unclipped(Lch(l, c, h): Lch) -> [f32; 3] {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    [
        4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_,
        -1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_,
        -0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_,
    ]
}

fn luminance(color: Lch) -> f32 {
    let [r, g, b] = linear(color);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn ratio(a: Lch, b: Lch) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

fn css(Lch(l, c, h): Lch) -> String {
    format!("oklch({l:.4} {c:.4} {h:.2})")
}

/// The `cssVars` file of a palette; token names and OKLCH values are plain ASCII, so no escaping is needed.
fn theme_json(tokens: &BTreeMap<String, Lch>) -> String {
    let body = tokens
        .iter()
        .map(|(name, color)| format!("\"{name}\": \"{}\"", css(*color)))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{{ \"name\": \"omarchy\", \"cssVars\": {{ \"theme\": {{ \"radius\": \"4px\", \
         \"font-sans\": \"Geist\", \"font-mono\": \"Geist Mono\" }}, \
         \"light\": {{ {body} }}, \"dark\": {{ {body} }} }} }}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::omarchy::parse;

    const TOKYO_NIGHT: &str = "accent\t#7aa2f7\nbackground\t#1a1b26\ndark_foreground\t#565f89\n\
        foreground\t#a9b1d6\nlighter_background\t#24283b\nmode\tdark\nmuted\t#414868\n\
        selection\t#292e42\n";
    const ROSE_PINE: &str = "accent\t#56949f\nbackground\t#faf4ed\ndark_foreground\t#9893a5\n\
        foreground\t#575279\nlighter_background\t#f2e9e1\nmode\tlight\nmuted\t#cecacd\n\
        selection\t#dfdad9\n";
    const DIM: &str = "accent\t#00008c\nbackground\t#626262\ndark_foreground\t#565f89\n\
        foreground\t#e8e8e8\nlighter_background\t#24283b\nmode\tdark\nmuted\t#414868\n\
        selection\t#292e42\n";
    const LATTE: &str = "accent\t#1e66f5\nbackground\t#eff1f5\ndark_foreground\t#9ca0b0\n\
        foreground\t#4c4f69\nlighter_background\t#dce0e8\nmode\tlight\nmuted\t#acb0be\n\
        selection\t#ccd0da\n";

    #[test]
    fn mapped_themes_meet_every_floor_in_nsh() {
        for (name, colors) in [("Tokyo Night", TOKYO_NIGHT), ("Catppuccin Latte", LATTE)] {
            let theme = theme(&parse(name, colors).unwrap()).unwrap();
            assert_eq!(failures(&theme), [], "{name}");
        }
    }

    #[test]
    fn adjustment_keeps_hue_and_chroma() {
        let omarchy = parse("Tokyo Night", TOKYO_NIGHT).unwrap();
        let mut tokens = roles(&omarchy);
        let before = tokens["muted-foreground"];
        meet_floors(&mut tokens).map_err(|e| panic!("{e}")).ok();
        let after = tokens["muted-foreground"];
        assert!(
            after.0 > before.0,
            "the quiet text lightens on a dark ground"
        );
        assert_eq!((after.1, after.2), (before.1, before.2));
        assert!(ratio(after, tokens["background"]) >= TEXT_FLOOR);
    }

    #[test]
    fn a_light_theme_with_a_mid_accent_meets_every_floor() {
        let omarchy = parse("rose-pine", ROSE_PINE).unwrap();
        let before = roles(&omarchy);
        let mut tokens = before.clone();
        meet_floors(&mut tokens).unwrap();
        for name in ["primary", "primary-foreground"] {
            assert_eq!(
                (tokens[name].1, tokens[name].2),
                (before[name].1, before[name].2),
                "{name}"
            );
        }
        assert!(ratio(tokens["primary-foreground"], tokens["primary"]) >= TEXT_FLOOR);
        assert_eq!(failures(&theme(&omarchy).unwrap()), []);
    }

    #[test]
    fn a_moved_color_keeps_its_hue_in_what_nsh_draws() {
        let omarchy = parse("X", DIM).unwrap();
        let drawn = theme(&omarchy).unwrap().primary.dark.to_rgb();
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let hue = lch([byte(drawn.r), byte(drawn.g), byte(drawn.b)]).2;
        let wanted = lch(omarchy.colors["accent"]).2;
        assert!((hue - wanted).abs() < 2.0, "{hue} for {wanted}");
    }

    #[test]
    fn nearest_built_in_follows_the_accent_hue() {
        assert_eq!(nearest(None, None), "graphite");
        let blue = nearest(Some([0x1e, 0x66, 0xf5]), Some(false));
        assert!(
            ["paper", "carbon", "iris", "slate"].contains(&blue),
            "{blue}"
        );
        assert_eq!(nearest(Some([0x9e, 0xce, 0x6a]), Some(true)), "moss");
    }

    #[test]
    fn every_official_omarchy_theme_maps_when_omarchy_is_there() {
        if !crate::omarchy::detected() {
            return;
        }
        let root = std::env::var("OMARCHY_PATH").expect("an Omarchy session sets OMARCHY_PATH");
        let themes = std::fs::read_dir(format!("{root}/themes")).unwrap();
        let mut mapped = 0;
        for dir in themes {
            let dir = dir.unwrap().path();
            let file = dir.join("colors.toml");
            let out = std::process::Command::new("omarchy-theme-color")
                .args(["--file", file.to_str().unwrap(), "--all"])
                .output()
                .unwrap();
            let name = dir.file_name().unwrap().to_string_lossy().into_owned();
            let read = parse(&name, &String::from_utf8(out.stdout).unwrap());
            // A theme without a palette (osaka-jade ships only backgrounds) cannot be read: the fallback's case.
            if !file.is_file() {
                assert!(read.is_err(), "{name}");
                continue;
            }
            assert_eq!(failures(&theme(&read.unwrap()).unwrap()), [], "{name}");
            mapped += 1;
        }
        assert!(mapped >= 5, "{mapped} themes");
    }

    #[test]
    fn oklch_of_white_and_black() {
        let white = lch([255, 255, 255]);
        assert!((white.0 - 1.0).abs() < 1e-3 && white.1 < 1e-3);
        assert!(lch([0, 0, 0]).0.abs() < 1e-3);
        assert!((ratio(Lch(1.0, 0.0, 0.0), Lch(0.0, 0.0, 0.0)) - 21.0).abs() < 0.01);
    }
}
