"""WCAG contrast of theme files, and the R14/R15 lightness adjustment.
usage: python tools/contrast.py [themes/x.json ...]   # default: every themes/*.json
"""
import colorsys
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MINIMUM = {"text": 4.5, "graphic": 3.0}


def rgb(hex_color):
    return [int(hex_color[i:i + 2], 16) / 255 for i in (1, 3, 5)]


def to_hex(channels):
    return "#" + "".join(f"{round(c * 255):02X}" for c in channels)


def luminance(hex_color):
    linear = [c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4 for c in rgb(hex_color)]
    return 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]


def contrast(a, b):
    low, high = sorted((luminance(a), luminance(b)))
    return (high + 0.05) / (low + 0.05)


def rotate(hex_color, degrees):
    hue, light, sat = colorsys.rgb_to_hls(*rgb(hex_color))
    return to_hex(colorsys.hls_to_rgb((hue + degrees / 360) % 1, light, sat))


def adjust(hex_color, background, minimum):
    """Keep hue and saturation; move HSL lightness away from the background until the contrast holds."""
    hue, light, sat = colorsys.rgb_to_hls(*rgb(hex_color))
    step = -0.001 if luminance(background) > 0.18 else 0.001
    while 0 <= light <= 1:
        candidate = to_hex(colorsys.hls_to_rgb(hue, light, sat))
        if contrast(candidate, background) >= minimum:
            return candidate
        light += step
    raise ValueError(f"{hex_color} cannot reach {minimum} on {background}")


def failures(css_vars, pairs):
    found = []
    for mode in ("light", "dark"):
        colors = css_vars[mode]
        for kind, minimum in MINIMUM.items():
            for fg, bg in pairs[kind]:
                ratio = contrast(colors[fg], colors[bg])
                if ratio < minimum:
                    found.append(f"{mode} {kind} {fg} on {bg}: {ratio:.2f} < {minimum}")
    return found


def main():
    pairs = json.loads((ROOT / "style" / "tokens.json").read_text(encoding="utf-8"))["contrast"]
    paths = [Path(p) for p in sys.argv[1:]] or sorted((ROOT / "themes").glob("*.json"))
    bad = 0
    for path in paths:
        if path.name == "index.json":
            continue
        found = failures(json.loads(path.read_text(encoding="utf-8"))["cssVars"], pairs)
        bad += len(found)
        print(f"{path.name}: {len(found)} failures")
        for line in found:
            print(f"  {line}")
    if bad:
        raise SystemExit(f"{bad} contrast failures")


if __name__ == "__main__":
    main()
