"""Builds the targets chapter's crops of the real snapshots and assets/lib/targets-data.js.

    python video/tools/targets.py    # assets/snaps/targets/<NNNN>-<target>-<mode>.png and the shot list

Each beat shows one component on six targets, cut from .nsh/snapshots/<target>/orthographic-light/NNNN.png:
  demo   the component's demo below its heading, cropped to its drawn pixels, one pt scale for the six
  page   the whole page, fitted to the column; on linux, whose tiling window is the gallery's wide layout, only the main pane
  square the page's demo square (the atlas crop: 390 pt below the component strip), for the last component's handoff
"""
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[2]
VIDEO = ROOT / "video"
SNAP = ROOT / ".nsh" / "snapshots"
OUT = VIDEO / "assets" / "snaps" / "targets"
TARGETS = ["ios", "android", "macos", "windows", "linux", "web"]
PAPER = np.array([0xEA, 0xE9, 0xE4])
COLUMN, DEMO_H, PAGE_H = 268, 400, 600
# pt scale and the top of the demo region (below the component strip) on each target's page
GEOMETRY = {"ios": (3, 774, 0), "android": (3, 739, 0), "macos": (2, 392, 0), "windows": (1.5, 294, 0),
            "linux": (1, 141, 256), "web": (1, 196, 0)}
# (mode, components) for bars 124-137, beat 0 the rule's split, 53-55 the handoff; page layouts use only 941 px linux pages.
LAYOUTS = [
    ("demo", ["0001", "0043", "0051", "0033", "0047", "0054", "0058"]),
    ("page", ["1239", "0144", "0153", "0199", "0206", "0267", "0160", "0260"]),
    ("demo", ["0211", "0215", "0162", "1066", "0327", "0329", "0319", "0318"]),
    ("page", ["0232", "0154", "0257", "0266", "0268", "0272", "0265", "1725"]),
    ("demo", ["0344", "0343", "0307", "0306", "0323", "1294", "1312", "1447"]),
    ("page", ["1615", "0886", "1789", "1213", "2187", "1559", "2542", "1273"]),
    ("demo", ["1501", "1618", "2071", "1846", "0301"]),
]


def page(target, n):
    im = Image.open(SNAP / target / "orthographic-light" / f"{n}.png").convert("RGBA")
    ground = Image.new("RGBA", im.size, tuple(PAPER) + (255,))
    return Image.alpha_composite(ground, im).convert("RGB")


def measure(target, n):
    """The page, the strip rule's bottom, and the demo's box (left, top, right, bottom) in page pixels."""
    scale, top, left = GEOMETRY[target]
    im = page(target, n)
    a = np.asarray(im).astype(int)
    ink = np.abs(a - PAPER).sum(axis=2) > 30
    strip = int(np.where(ink[:top].mean(axis=1) > 0.5)[0][-1]) + 1
    edge = round(12 * scale)
    ink[:, :left + edge] = False
    ink[:, -edge:] = False
    ink[-edge:, :] = False
    rows = np.where(ink[top:].any(axis=1))[0] + top
    head = int(rows[0])
    body = int(rows[rows >= head + 36 * scale][0])
    bottom = int(rows[-1]) + 1
    cols = np.where(ink[body:bottom].any(axis=0))[0]
    return im, strip, (int(cols[0]), body, int(cols[-1]) + 1, bottom)


def pane(im):
    """The gallery's main pane on a wide page: below the top bar's rule and right of the domain tree's divider, both found as ink lines."""
    ink = np.abs(np.asarray(im).astype(int) - PAPER).sum(axis=2) > 30
    rule = np.where(ink.mean(axis=1) > 0.9)[0]
    top = int(rule[np.argmax(np.diff(np.append(rule, -1)) != 1)]) + 1
    divider = np.where(ink[top:].mean(axis=0) > 0.9)[0]
    left = int(divider[np.argmax(np.diff(np.append(divider, -1)) != 1)]) + 1
    return im.crop((left, top, im.width, im.height))


def save(im, n, target, mode):
    OUT.mkdir(parents=True, exist_ok=True)
    name = f"{n}-{target}-{mode}.png"
    im.save(OUT / name, optimize=True)
    return {"src": f"assets/snaps/targets/{name}", "w": im.width, "h": im.height}


def resize(im, w, h):
    return im.resize((max(1, round(w)), max(1, round(h))), Image.LANCZOS)


def shot(mode, n):
    shots = {}
    measured = {t: measure(t, n) for t in TARGETS}
    if mode == "demo":
        pts = {t: ((b[2] - b[0]) / GEOMETRY[t][0], (b[3] - b[1]) / GEOMETRY[t][0]) for t, (_, _, b) in measured.items()}
        s = min(1.0, min(COLUMN / w for t, (w, _) in pts.items() if t != "linux"), min(DEMO_H / h for _, h in pts.values()))
        for t, (im, _, b) in measured.items():
            w, h = pts[t]
            k = min(s, COLUMN / w, DEMO_H / h) / GEOMETRY[t][0]
            shots[t] = save(resize(im.crop(b), (b[2] - b[0]) * k, (b[3] - b[1]) * k), n, t, mode)
    elif mode == "page":
        for t, (im, _, _) in measured.items():
            if t == "linux":
                im = pane(im)
            k = min(COLUMN / im.width, PAGE_H / im.height)
            shots[t] = save(resize(im, im.width * k, im.height * k), n, t, mode)
    else:
        for t, (im, strip, b) in measured.items():
            scale = GEOMETRY[t][0]
            x, side = b[0] - 24 * scale, 390 * scale
            clean, edge = im.copy(), round(12 * scale)
            ImageDraw.Draw(clean).rectangle((im.width - edge, 0, im.width, im.height), fill=tuple(PAPER))
            square = clean.crop((round(x), strip, round(x + side), round(strip + side)))
            shots[t] = save(resize(square, COLUMN, COLUMN), n, t, mode)
    return shots


def main():
    names = {r["number"]: r["name"] for r in json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))}
    beats, beat = [], 1
    for layout, (mode, numbers) in enumerate(LAYOUTS):
        for n in numbers:
            beats.append({"beat": beat, "layout": layout, "mode": mode, "number": n, "name": names[n].upper(), "shots": shot(mode, n)})
            if n == LAYOUTS[-1][1][-1]:
                beats[-1]["squares"] = shot("square", n)
            beat += 1
        beat = 8 * (layout + 1)
    path = VIDEO / "assets" / "lib" / "targets-data.js"
    path.write_text("// Generated by video/tools/targets.py: the targets chapter's components, one per beat, and their crops.\n"
                    "window.TARGET_SHOTS = " + json.dumps(beats, separators=(",", ":")) + ";\n", encoding="utf-8")
    print(f"targets: {len(beats)} beats, {len(beats) * len(TARGETS)} crops -> {path.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
