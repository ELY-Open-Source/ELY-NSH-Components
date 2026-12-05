#!/usr/bin/env python3
"""Screenshot snapshots of every gallery demo in every theme and appearance, and a contrast check of the pixels (A47)."""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
NSH = ROOT / ".tools" / "nsh" / "bin" / ("nsh.exe" if os.name == "nt" else "nsh")
GALLERY = ROOT / "apps" / "gallery"
WORK = GALLERY / ".nsh" / "snap"
SHOTS = ROOT / ".nsh" / "snapshots"
TARGETS = ("ios", "android", "macos", "windows", "linux", "web")
TOUCH = ("ios", "android")
SCHEMES = ("light", "dark")
SETTLE_MS = 400
# A rendered pixel is a token's color within this many levels per channel.
TOLERANCE = 3
# Pixels of a front color within this distance of a ground color are drawn on it.
REACH = 2
# Fewer front pixels on a ground than this is antialiasing noise, not a drawn pair.
MIN_TOUCH = 4
LINE = re.compile(r"@@snap (floors|themes|palette|failed|shot) (.*)$")


def log(message: str) -> None:
    print(f"snap: {message}", file=sys.stderr, flush=True)


def posix(path: Path, start: Path) -> str:
    return os.path.relpath(path, start).replace(os.sep, "/")


def fixture_source(demo: Path) -> str:
    """Mounts one demo; logs the contrast floors, the theme ids, and the palette with its theme and scheme each time it changes."""
    return (
        'import { colorScheme, effect, host, mount, signal, token, View } from "nsh";\n'
        'import { Themes } from "ely-nsh";\n'
        f'import Demo from {json.dumps(posix(demo.with_suffix(""), WORK))};\n\n'
        "const floors = Themes.floors();\n"
        "const names = [...new Set(floors.flatMap((f) => f.split(\" \").slice(0, 2)))];\n"
        "console.log(`@@snap floors ${JSON.stringify(floors)}`);\n"
        "console.log(`@@snap themes ${JSON.stringify(Themes.ids())}`);\n"
        "const current = signal<string | null>(null);\n"
        "host.on(\"theme\", (id) => {\n"
        "  Themes.set(String(id))\n"
        "    .then(() => current.set(String(id)))\n"
        "    .catch((error) => console.log(`@@snap failed ${JSON.stringify({ theme: id, error: String(error) })}`));\n"
        "});\n"
        "effect(() => {\n"
        "  const palette = Object.fromEntries(names.map((n) => [n, token(n as Parameters<typeof token>[0])]));\n"
        "  const shown = { theme: current(), scheme: colorScheme(), palette };\n"
        "  console.log(`@@snap palette ${JSON.stringify(shown)}`);\n"
        "});\n\n"
        "function Fixture() {\n"
        '  return (\n    <View class="flex-1 p-6 bg-background">\n      <Demo />\n    </View>\n  );\n}\n\n'
        "mount(Fixture);\n"
    )


def shots_dir(target: str, only: str | None) -> Path:
    """Where a run's screenshots go: a partial run never overwrites the full run's pictures."""
    return WORK / "only" / target if only else SHOTS / target


def test_source(entries: list[dict], themes: list[str], target: str, shots: Path) -> str:
    """One test per component: every theme in light and dark, a screenshot of each."""
    size = "" if target in TOUCH else ", width: 1200, height: 800"
    tests = []
    for entry in entries:
        name = entry["name"]
        out = posix(shots / name, ROOT)
        tests.append(
            f"test({json.dumps(name)}, async () => {{\n"
            f"  const app = await open(\"./{name}.tsx\", {{ colorScheme: \"light\"{size} }});\n"
            f"  await app.wait({SETTLE_MS});\n"
            f"  for (const theme of {json.dumps(themes)}) {{\n"
            "    await app.host.send(\"theme\", theme);\n"
            f"    for (const scheme of {json.dumps(list(SCHEMES))}) {{\n"
            "      await app.setColorScheme(scheme);\n"
            f"      await app.wait({SETTLE_MS});\n"
            f"      const path = `{out}/${{theme}}-${{scheme}}.png`;\n"
            "      console.log(`@@snap shot ${JSON.stringify({ name: "
            f"{json.dumps(name)}, theme, scheme, path }})}}`);\n"
            "      await app.screenshot(path);\n"
            "    }\n"
            "  }\n"
            "}, 600_000);\n"
        )
    return 'import { open, test } from "nsh/test";\n\n' + "\n".join(tests)


def entries_of(only: str | None) -> list[dict]:
    manifest = json.loads((ROOT / "manifest.json").read_text(encoding="utf-8"))
    chosen = [e for e in manifest if not only or e["name"] in only.split(",")]
    missing = [e["name"] for e in chosen if not e["demo"]]
    if missing:
        raise SystemExit(f"no demo for {', '.join(missing)}")
    return chosen


def theme_ids() -> list[str]:
    """The theme ids in the crate's order: the theme files `themes.rs` lists."""
    source = (ROOT / "crates" / "ely-nsh" / "src" / "style" / "themes.rs").read_text(encoding="utf-8")
    ids = re.findall(r'\("(\w+)", include_str!\("\.\./\.\./themes/\w+\.json"\)\)', source)
    if not ids:
        raise RuntimeError("no themes in themes.rs")
    return ids


def run(args: argparse.Namespace) -> int:
    entries = entries_of(args.only)
    themes = theme_ids()
    shots_root = shots_dir(args.target, args.only)
    WORK.mkdir(parents=True, exist_ok=True)
    for entry in entries:
        (WORK / f"{entry['name']}.tsx").write_text(fixture_source(ROOT / entry["demo"]), encoding="utf-8")
        # NSH writes a screenshot into an existing directory only.
        (shots_root / entry["name"]).mkdir(parents=True, exist_ok=True)
    test = WORK / f"snap-{args.target}.test.ts"
    test.write_text(test_source(entries, themes, args.target, shots_root), encoding="utf-8")
    command = [str(NSH), "-v", "test", str(test), "--target", args.target]
    log(" ".join(command))
    transcript = []
    proc = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                            text=True, encoding="utf-8", errors="replace", cwd=ROOT)
    assert proc.stdout
    for raw in proc.stdout:
        transcript.append(raw)
    code = proc.wait()
    (WORK / f"snap-{args.target}.log").write_text("".join(transcript), encoding="utf-8")
    if code != 0:
        raise RuntimeError(f"nsh test exited with {code}; log: {WORK / f'snap-{args.target}.log'}")
    shots = shots_of(transcript)
    gaps = missing_shots([e["name"] for e in entries], themes, shots)
    if gaps:
        raise RuntimeError(f"incomplete snapshots: {gaps}")
    record = {"target": args.target, "device": args.device, "date": time.strftime("%Y-%m-%d"),
              "shots": [judge_shot(shot) for shot in shots]}
    # A partial run never replaces the target's full record.
    out = WORK / f"snap-{args.target}-only.json" if args.only else ROOT / "docs" / "snapshots" / f"{args.target}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    failures = [s for s in record["shots"] if s["failures"]]
    log(f"{len(record['shots'])} screenshots, {len(failures)} with contrast failures; wrote {out}")
    return 1 if failures else 0


def shots_of(transcript: list[str]) -> list[dict]:
    """Each screenshot with the floors and the palette its app logged last, which must be for the shot's theme and scheme."""
    floors: list[str] | None = None
    shown: dict | None = None
    shots = []
    for raw in transcript:
        found = LINE.search(raw.rstrip())
        if not found:
            continue
        kind, value = found.group(1), json.loads(found.group(2))
        if kind == "floors":
            floors = value
        elif kind == "palette":
            shown = value
        elif kind == "failed":
            raise RuntimeError(f"theme {value['theme']} failed to apply: {value['error']}")
        elif kind == "shot":
            if floors is None or shown is None:
                raise RuntimeError(f"screenshot {value['path']} before its app logged floors and palette")
            if (shown["theme"], shown["scheme"]) != (value["theme"], value["scheme"]):
                raise RuntimeError(f"screenshot {value['path']} shows {shown['theme']}/{shown['scheme']}, "
                                   f"not {value['theme']}/{value['scheme']}")
            shots.append({**value, "floors": floors, "palette": shown["palette"]})
    return shots


def missing_shots(names: list[str], themes: list[str], shots: list[dict]) -> dict:
    """Expected shots absent, shot twice, or without their file."""
    expected = {(n, t, s) for n in names for t in themes for s in SCHEMES}
    taken = [(s["name"], s["theme"], s["scheme"]) for s in shots]
    gaps = {
        "missing": sorted(expected - set(taken)),
        "repeated": sorted({k for k in taken if taken.count(k) > 1}),
        "unexpected": sorted(set(taken) - expected),
        "no file": sorted(s["path"] for s in shots if not (ROOT / s["path"]).is_file()),
    }
    return {k: v for k, v in gaps.items() if v}


def judge_shot(shot: dict) -> dict:
    path = ROOT / shot["path"]
    pixels = np.asarray(Image.open(path).convert("RGB"), dtype=np.int16)
    return {"name": shot["name"], "theme": shot["theme"], "scheme": shot["scheme"], "path": shot["path"],
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "failures": contrast_failures(pixels, shot["palette"], shot["floors"])}


def rgb(color: str) -> tuple[int, int, int, int]:
    value = color.lstrip("#")
    if len(value) == 6:
        value += "ff"
    return tuple(int(value[i:i + 2], 16) for i in range(0, 8, 2))  # type: ignore[return-value]


def luminance(color: tuple[int, ...]) -> float:
    def channel(c: int) -> float:
        s = c / 255
        return s / 12.92 if s <= 0.04045 else ((s + 0.055) / 1.055) ** 2.4

    r, g, b = (channel(c) for c in color[:3])
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def ratio(a: tuple[int, ...], b: tuple[int, ...]) -> float:
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def grow(mask: np.ndarray, reach: int) -> np.ndarray:
    """`mask` widened by `reach` pixels in every direction."""
    out = mask.copy()
    for dy in range(-reach, reach + 1):
        for dx in range(-reach, reach + 1):
            shifted = np.zeros_like(mask)
            ys = slice(max(dy, 0), mask.shape[0] + min(dy, 0))
            yd = slice(max(-dy, 0), mask.shape[0] + min(-dy, 0))
            xs = slice(max(dx, 0), mask.shape[1] + min(dx, 0))
            xd = slice(max(-dx, 0), mask.shape[1] + min(-dx, 0))
            shifted[ys, xs] = mask[yd, xd]
            out |= shifted
    return out


def contrast_failures(pixels: np.ndarray, palette: dict[str, str], floors: list[str]) -> list[dict]:
    """Every front token color drawn on a ground token color below the front's floor.

    Fronts and grounds are the tokens the floors name; a front's floor is the highest floor it is held to.
    Pixels are classified where they match a token's opaque color, so antialiased edges count for nothing;
    the ratio is measured on the screenshot's own colors of those pixels, the worst pair of colors that each cover MIN_TOUCH pixels."""
    pairs = [f.split(" ") for f in floors]
    floor_of: dict[str, float] = {}
    for front, _, value in pairs:
        floor_of[front] = max(floor_of.get(front, 0.0), float(value))
    grounds = {back for _, back, _ in pairs}
    colors: dict[tuple[int, ...], set[str]] = {}
    for name, value in palette.items():
        color = rgb(value)
        if color[3] == 255:
            colors.setdefault(color[:3], set()).add(name)
    masks = {c: (np.abs(pixels - np.array(c)) <= TOLERANCE).all(axis=2) for c in colors}
    near = {c: grow(masks[c], REACH) for c, names in colors.items() if names & grounds and masks[c].any()}
    found = {name for c, names in colors.items() if masks[c].any() for name in names}
    if "background" not in found or not found & set(floor_of):
        # Color management or a wrong palette: no token color is in the picture, so nothing could be judged.
        return [{"error": "the palette's ground or fronts are not in the picture", "found": sorted(found)}]
    failures = []
    # A front drawn in its own ground's color cannot be told apart in pixels: the listed pair fails on its colors.
    for front, back, value in pairs:
        if front in found and back in found and rgb(palette[front])[:3] == rgb(palette[back])[:3]:
            failures.append({"front": [front], "ground": [back], "ratio": 1.0, "floor": float(value), "pixels": 0})
    for front, front_names in colors.items():
        floor = max((floor_of[n] for n in front_names if n in floor_of), default=0.0)
        if not floor or not masks[front].any():
            continue
        for ground, ground_names in colors.items():
            if ground == front or ground not in near:
                continue
            drawn = masks[front] & near[ground]
            touching = int(drawn.sum())
            if touching < MIN_TOUCH:
                continue
            value = measured_ratio(pixels[drawn], pixels[masks[ground] & grow(masks[front], REACH)])
            if value is not None and value < floor:
                failures.append({"front": sorted(front_names), "ground": sorted(ground_names),
                                 "ratio": round(value, 2), "floor": floor, "pixels": touching})
    return failures


def measured_ratio(front: np.ndarray, ground: np.ndarray) -> float | None:
    """The lowest ratio between the rendered colors of two pixel sets, colors covering MIN_TOUCH pixels where there are any."""
    def lum(pixels: np.ndarray) -> np.ndarray:
        colors, counts = np.unique(pixels.reshape(-1, 3), axis=0, return_counts=True)
        # Shades each too few to count still make the pair: then every shade is judged.
        kept = colors[counts >= MIN_TOUCH] if (counts >= MIN_TOUCH).any() else colors
        return np.array([luminance(tuple(int(v) for v in c)) for c in kept])

    lf, lg = lum(front), lum(ground)
    if not lf.size or not lg.size:
        return None
    high, low = np.maximum(lf[:, None], lg[None, :]), np.minimum(lf[:, None], lg[None, :])
    return float(((high + 0.05) / (low + 0.05)).min())


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    shoot = sub.add_parser("run")
    shoot.add_argument("--target", required=True, choices=TARGETS)
    shoot.add_argument("--device", required=True, help="the device the screenshots come from")
    shoot.add_argument("--only", help="comma-separated components")
    shoot.set_defaults(func=run)
    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
