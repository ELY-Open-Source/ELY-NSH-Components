//! Theme 11 `omarchy` over the 23 official palettes of omarchy 4.5.0-3 (MIT), copied to `tests/omarchy/`.

use std::{collections::HashMap, path::Path};

use ely_nsh_base::omarchy::{accent, contrast, map, nearest, parse};

#[test]
fn every_official_palette_maps_with_every_contrast_pair_holding() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/omarchy");
    let mut modes = HashMap::new();
    for entry in std::fs::read_dir(dir).expect("the palettes") {
        let path = entry.expect("a palette").path();
        let raw = parse(&std::fs::read_to_string(&path).expect("readable"));
        let mapped = map(&raw, false).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        assert_eq!(mapped.dark, raw["mode"] == "dark", "{}", path.display());
        assert_eq!(mapped.roles.len(), 31, "{}", path.display());
        *modes.entry(mapped.dark).or_insert(0) += 1;
    }
    assert_eq!(modes, HashMap::from([(true, 18), (false, 5)]));
}

#[test]
fn the_tokyo_night_roles_take_its_palette() {
    let text = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/omarchy/tokyo-night.toml"),
    )
    .expect("readable");
    let mapped = map(&parse(&text), false).expect("maps");
    assert_eq!(mapped.roles["background"], 0x1a1b26);
    assert_eq!(mapped.roles["card"], 0x24283b);
    assert_eq!(mapped.roles["accent"], 0x7aa2f7);
    assert!(contrast(mapped.roles["muted-foreground"], 0x1a1b26) >= 4.5);
    assert_ne!(
        mapped.roles["muted-foreground"], 0x565f89,
        "moved for contrast"
    );
}

#[test]
fn parsing_follows_omarchy_theme_color() {
    let raw = parse(
        "# a comment\nbackground = \"#101010\" # trailing\n'foreground'='#eeeeee'\nmode = dark\n\n",
    );
    assert_eq!(raw["background"], "#101010");
    assert_eq!(raw["foreground"], "#eeeeee");
    assert_eq!(raw["mode"], "dark");
    assert_eq!(raw.len(), 3);
}

#[test]
fn an_ansi_only_palette_takes_the_fallbacks() {
    let raw = parse(
        "color0 = \"#202020\"\ncolor1 = \"#e06060\"\ncolor2 = \"#60c060\"\ncolor7 = \"#d0d0d0\"\ncolor8 = \"#707070\"\naccent = \"#6090e0\"\n",
    );
    let mapped = map(&raw, false).expect("maps");
    assert!(mapped.dark, "background luminance below the midpoint");
    assert_eq!(mapped.roles["background"], 0x202020);
    assert_eq!(
        mapped.roles["ely-inverse"], 0x101010,
        "darker_background is background mixed 50% toward black"
    );
}

#[test]
fn a_bright_background_without_a_mode_is_light() {
    let bright = parse(
        "background = \"#f0f0f0\"\ndark_background = \"#e6e6e6\"\nforeground = \"#202020\"\naccent = \"#4070d0\"\nred = \"#c03030\"\ngreen = \"#308030\"\n",
    );
    assert!(!map(&bright, false).expect("maps").dark);
}

#[test]
fn a_palette_missing_its_accent_errs() {
    let raw = parse(
        "background = \"#202020\"\nforeground = \"#d0d0d0\"\nred = \"#e06060\"\ngreen = \"#60c060\"\n",
    );
    assert_eq!(map(&raw, false).unwrap_err(), "colors.toml has no `accent`");
}

#[test]
fn a_palette_missing_a_color_falls_back_by_its_accent() {
    let raw = parse(
        "background = \"#202020\"\nforeground = \"#d0d0d0\"\naccent = \"#7aa2f7\"\ngreen = \"#60c060\"\n",
    );
    assert_eq!(map(&raw, false).unwrap_err(), "colors.toml has no `red`");
    assert_eq!(accent(&raw).map(nearest), Some("cobalt"));
    assert_eq!(accent(&parse("accent = \"blue\"\n")), None);
}

#[test]
fn the_fallback_is_the_nearest_hue() {
    assert_eq!(nearest(0x7aa2f7), "cobalt");
    assert_eq!(nearest(0x6e6e6e), "orthographic");
    assert_eq!(nearest(0xe68e0d), "amber");
}
