#!/usr/bin/env python3
"""Writes the ten built-in themes as NSH theme files (shadcn `cssVars`): one neutral ground and one accent each."""

from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "crates" / "ely-nsh" / "themes"

# id, ground hue, ground chroma, accent hue, accent chroma (light), accent chroma (dark)
THEMES = [
    ("graphite", 250, 0.004, 45, 0.14, 0.13),
    ("paper", 85, 0.008, 245, 0.12, 0.11),
    ("slate", 235, 0.008, 195, 0.09, 0.09),
    ("moss", 140, 0.008, 150, 0.11, 0.12),
    ("ochre", 75, 0.008, 70, 0.11, 0.12),
    ("rust", 40, 0.008, 30, 0.14, 0.12),
    ("iris", 290, 0.008, 295, 0.13, 0.11),
    ("signal", 100, 0.004, 100, 0.11, 0.14),
    ("carbon", 0, 0.0, 270, 0.13, 0.11),
    ("rose", 350, 0.006, 355, 0.13, 0.11),
]

# Lightness of each ground role; the accent sits at ACCENT's lightness with its hue and chroma.
GROUND = {
    "light": {"background": 0.975, "muted": 0.94, "foreground": 0.18, "muted-foreground": 0.46, "border": 0.60,
              "chart": (0.25, 0.36, 0.46, 0.56)},
    "dark": {"background": 0.17, "muted": 0.22, "foreground": 0.95, "muted-foreground": 0.72, "border": 0.55,
             "chart": (0.90, 0.80, 0.70, 0.60)},
}
ACCENT = {"light": 0.53, "dark": 0.76}


def oklch(l: float, c: float, h: float) -> str:
    return f"oklch({l:.3f} {c:.3f} {h:g})"


def appearance(name: str, ground_hue: float, ground_chroma: float, accent_hue: float, chroma: float) -> dict:
    g = GROUND[name]
    ground = {role: oklch(g[role], ground_chroma, ground_hue) for role in g if role != "chart"}
    accent = oklch(ACCENT[name], chroma, accent_hue)
    # Text on the accent: the light ground on a dark-enough accent, the dark ground on a light one.
    on_accent = ground["background"] if name == "dark" else oklch(0.985, ground_chroma, ground_hue)
    vars = {
        "background": ground["background"],
        "foreground": ground["foreground"],
        "card": ground["background"],
        "card-foreground": ground["foreground"],
        "popover": ground["background"],
        "popover-foreground": ground["foreground"],
        "primary": accent,
        "primary-foreground": on_accent,
        "secondary": ground["muted"],
        "secondary-foreground": ground["foreground"],
        "muted": ground["muted"],
        "muted-foreground": ground["muted-foreground"],
        "accent": ground["muted"],
        "accent-foreground": ground["foreground"],
        # One accent: errors and destructive actions are marked with it too, never with a second hue.
        "destructive": accent,
        "border": ground["border"],
        "input": ground["border"],
        "ring": accent,
        "chart-1": accent,
        "sidebar": ground["background"],
        "sidebar-foreground": ground["foreground"],
        "sidebar-primary": accent,
        "sidebar-primary-foreground": on_accent,
        "sidebar-accent": ground["muted"],
        "sidebar-accent-foreground": ground["foreground"],
        "sidebar-border": ground["border"],
        "sidebar-ring": accent,
    }
    for i, lightness in enumerate(g["chart"], start=2):
        vars[f"chart-{i}"] = oklch(lightness, ground_chroma, ground_hue)
    return vars


def theme(spec: tuple) -> dict:
    name, ground_hue, ground_chroma, accent_hue, light_chroma, dark_chroma = spec
    return {
        "name": name,
        "cssVars": {
            "theme": {"radius": "4px", "font-sans": "Geist", "font-mono": "Geist Mono"},
            "light": appearance("light", ground_hue, ground_chroma, accent_hue, light_chroma),
            "dark": appearance("dark", ground_hue, ground_chroma, accent_hue, dark_chroma),
        },
    }


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    for spec in THEMES:
        path = OUT / f"{spec[0]}.json"
        path.write_text(json.dumps(theme(spec), indent=2) + "\n", encoding="utf-8")
        print(f"themes: wrote {path.relative_to(ROOT)}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main())
