#!/usr/bin/env python3
"""Builds the website into `.nsh/www`: the landing page from `site/` with its copy, the data it draws (catalog,
themes, frame times, snapshot hashes), the fonts, the icons and the WASM gallery under `/gallery/`.

    python tools/website.py build                     # into `.nsh/www`; ELY_SITE_ORIGIN makes og:image absolute
    python tools/website.py serve --port N --out DIR  # build into DIR, serve it with the gallery and local snapshots
    python tools/website.py icon                      # writes the app icons nsh.json names into `assets/`
"""
import argparse
import html
import http.server
import json
import os
import re
import shutil
import statistics
import sys
import threading
import urllib.parse
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
SITE = ROOT / "site"
OUT = ROOT / ".nsh" / "www"
GALLERY = ROOT / ".nsh" / "site" / "ELY NSH UI GALLERY"
FONTS = ROOT / "crates" / "ely-base" / "assets" / "fonts"
SHOTS = ROOT / ".nsh" / "snapshots"
SNAPSHOTS = ROOT / "snapshots" / "index.json"
# The last base component; the numbers after it are examples (A86).
LAST_BASE = 360
# The app icons nsh.json names: full bleed, and inset to 824 of 1024 px for macOS.
ICONS = {ROOT / "assets" / "icon.png": 0, ROOT / "assets" / "icon-macos.png": 100}
DOMAINS = {"通用": "general", "硬件控件": "hardware", "金融交易": "finance", "银行支付": "banking",
           "电商零售": "commerce", "物流仓储": "logistics", "医疗健康": "medical", "教育": "education",
           "SaaS 后台": "saas", "开发者工具": "devtools", "音频/音乐制作": "audio", "视频/影像": "video",
           "智能家居": "home", "汽车/车机": "car", "出行/地图": "travel", "社交/IM": "social", "内容/媒体": "media",
           "游戏": "game", "工业控制": "industry", "能源": "energy", "政务/城市": "gov", "AI/Agent 工作台": "ai"}
TARGETS = ("ios", "android", "macos", "windows", "linux", "web")
# Frame-time files drawn on the budget sheet, by the target name the page shows.
PERF = {"windows": "windows", "macos": "macos", "linux": "omarchy"}
INK, BONE, VERMILION = (0x11, 0x11, 0x11), (0xF7, 0xF6, 0xF2), (0xFF, 0x44, 0x00)


def read(path):
    return json.loads(Path(path).read_text(encoding="utf-8"))


def write(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8", newline="\n")


def dump(data):
    return json.dumps(data, ensure_ascii=False, separators=(",", ":"))


def components():
    """The library's components: the base numbers that are not an alias of another (A86)."""
    records = read(ROOT / "manifest.json")
    return sum(1 for r in records if int(r["number"]) <= LAST_BASE and not r.get("aliasOf"))


def catalog():
    """Domains in catalog order, each with its first number, count and subcategory runs, plus every name."""
    domains, names = [], []
    for number, record in enumerate(read(ROOT / "catalog" / "catalog.json"), 1):
        assert int(record["number"]) == number, record
        names.append(record["name"])
        key = DOMAINS[record["domain"]]
        if not domains or domains[-1]["key"] != key:
            assert all(d["key"] != key for d in domains), f"domain {key} is split"
            domains.append({"key": key, "first": number, "count": 0, "groups": [], "zh": []})
        domain = domains[-1]
        domain["count"] += 1
        if not domain["zh"] or domain["zh"][-1] != record["subcategory"]:
            assert record["subcategory"] not in domain["zh"], f"group {record['subcategory']} is split"
            domain["zh"].append(record["subcategory"])
            domain["groups"].append([number, 0])
        domain["groups"][-1][1] += 1
    for domain in domains:
        del domain["zh"]
    return {"domains": domains, "names": names}


def themes():
    """Every theme with its light and dark colour roles, in the theme index order."""
    out = []
    for entry in read(ROOT / "themes" / "index.json"):
        roles = read(ROOT / "themes" / f"{entry['id']}.json")["cssVars"]
        out.append({"id": entry["id"], "name": entry["name"], "hue": entry["hue"],
                    "light": roles["light"], "dark": roles["dark"]})
    return out


def perf():
    """Per target: scenario and pass counts, median worst frame, timed scenarios as [max ms, pass, name]; errors fail."""
    names, index, targets = [], {}, {}
    for target, file in PERF.items():
        scenarios = read(ROOT / "perf" / "results" / f"{file}.json")["scenarios"]
        points = []
        for scenario in scenarios:
            if scenario["name"] not in index:
                index[scenario["name"]] = len(names)
                names.append(scenario["name"])
            if "max" in scenario:
                points.append([round(scenario["max"], 2), int(bool(scenario["pass"])), index[scenario["name"]]])
        points.sort()
        targets[target] = {"scenarios": len(scenarios), "pass": sum(bool(s["pass"]) for s in scenarios),
                           "median": round(statistics.median(p[0] for p in points), 2), "points": points}
    return {"names": names, "targets": targets}


def snaps():
    """Default snapshot hashes by hundred: `{chunk: {number: {target: sha}}}` with chunk = (number - 1) // 100."""
    chunks = {}
    for page, targets in read(SNAPSHOTS).items():
        shots = {t: v["orthographic-light"] for t, v in targets.items() if "orthographic-light" in v}
        chunks.setdefault((int(page) - 1) // 100, {})[page] = shots
    return chunks


def mark(size):
    """The third-angle projection symbol in bone on the cut ink tile with the vermilion dot, drawn at 16x and scaled."""
    from PIL import Image, ImageDraw
    scale = size * 16 / 24
    image = Image.new("RGBA", (size * 16, size * 16), (0, 0, 0, 0))
    draw = ImageDraw.Draw(image)
    s = lambda *points: [round(v * scale) for v in points]
    draw.polygon(s(0, 0, 20, 0, 24, 4, 24, 24, 0, 24), fill=INK)
    line = BONE
    width = round(1.5 * scale)
    draw.line(s(3, 6.75, 6.75, 10.5, 6.75, 13.5, 3, 17.25, 3, 6.75, 6.75, 10.5), fill=line, width=width, joint="curve")
    draw.ellipse(s(9.5, 6, 21.5, 18), outline=line, width=width)
    draw.ellipse(s(14, 10.5, 17, 13.5), fill=line)
    draw.ellipse(s(18.75, 18.75, 22.25, 22.25), fill=VERMILION)
    return image.resize((size, size), Image.LANCZOS)


def render(template, copy, raw):
    """`{{key}}` becomes the escaped copy text; `{{=name}}` the raw value; an unknown key stops the build."""
    def fill(match):
        key = match.group(1)
        if key.startswith("="):
            return raw[key[1:]]
        if key not in copy:
            sys.exit(f"site/index.html: no copy for {key}")
        return html.escape(copy[key])
    return re.sub(r"\{\{\s*(=?[\w.-]+)\s*\}\}", fill, template)


def sync(source, target):
    """Copies changed files from `source` into `target` and drops the ones `source` no longer has."""
    seen = set()
    for file in source.rglob("*"):
        if not file.is_file():
            continue
        out = target / file.relative_to(source)
        seen.add(out)
        if out.exists() and out.stat().st_size == file.stat().st_size and out.stat().st_mtime >= file.stat().st_mtime:
            continue
        out.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(file, out)
    for file in target.rglob("*"):
        if file.is_file() and file not in seen:
            file.unlink()


def build(out, gallery):
    """Writes the site into `out`; `gallery` (the web package) is copied under `gallery/` unless it is None."""
    copy = read(SITE / "copy.json")
    out.mkdir(parents=True, exist_ok=True)
    for entry in out.iterdir():
        if entry.name != "gallery":
            shutil.rmtree(entry) if entry.is_dir() else entry.unlink()
    for folder in ("css", "js"):
        shutil.copytree(SITE / folder, out / folder)
    for font in FONTS.glob("*.woff2"):
        (out / "fonts").mkdir(exist_ok=True)
        shutil.copy2(font, out / "fonts" / font.name)
    library, palette = catalog(), themes()
    write(out / "data" / "catalog.json", dump(library))
    write(out / "data" / "perf.json", dump(perf()))
    for chunk, pages in snaps().items():
        write(out / "data" / "snap" / f"{chunk:02}.json", dump(pages))
    for name in ("favicon.svg", "og.png"):
        shutil.copy2(SITE / name, out / name)
    for name, size in (("favicon.png", 32), ("apple-touch-icon.png", 180), ("icon-512.png", 512)):
        mark(size).save(out / name)
    raw = {"themes": dump(palette), "copy": dump(copy).replace("</", "<\\/"), "domains": dump(library["domains"]),
           "og.image": os.environ.get("ELY_SITE_ORIGIN", "").rstrip("/") + "/og.png",
           "count.components": str(components()), "count.examples": str(len(library["names"]) - LAST_BASE),
           "count.targets": str(len(TARGETS)), "count.themes": str(len(palette))}
    write(out / "index.html", render((SITE / "index.html").read_text(encoding="utf-8"), copy, raw))
    write(out / "_headers", "/fonts/*\n  Cache-Control: public, max-age=31536000, immutable\n")
    if gallery is not None:
        if not gallery.exists():
            sys.exit(f"no gallery at {gallery}; run `nsh package --target web -o .nsh/site` first")
        sync(gallery, out / "gallery")
    print(f"built {out}")


class Handler(http.server.SimpleHTTPRequestHandler):
    """Serves the built site uncached, `/gallery/` from the web package and `/snap/<sha>.png` from `.nsh/snapshots`."""
    shots, root, gallery = {}, OUT, GALLERY
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm",
                      ".js": "text/javascript", ".mjs": "text/javascript"}

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(self.root), **kwargs)

    def translate_path(self, path):
        path = path.split("?")[0].split("#")[0]
        if path in ("/", "/index.html"):
            fresh()
        found = re.fullmatch(r"/snap/([0-9a-f]{64})\.png", path)
        if found and found.group(1) in self.shots:
            return str(self.shots[found.group(1)])
        if path.startswith("/gallery/"):
            inner = path[len("/gallery/"):] or "index.html"
            return str(self.gallery / urllib.parse.unquote(inner))
        return super().translate_path(path)

    def end_headers(self):
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def log_message(self, *args):
        pass


BUILT = {"stamp": None, "out": OUT}
LOCK = threading.Lock()


def fresh():
    """Rebuilds the served site (without the gallery copy) when anything under `site/` changed since the last build."""
    with LOCK:
        stamp = max(f.stat().st_mtime for f in SITE.rglob("*") if f.is_file())
        if stamp != BUILT["stamp"]:
            build(BUILT["out"], None)
            BUILT["stamp"] = stamp


def serve(port, out, gallery):
    BUILT["out"] = out
    fresh()
    Handler.root, Handler.gallery = out, gallery
    for page, targets in read(SNAPSHOTS).items():
        for target, variants in targets.items():
            for variant, sha in variants.items():
                Handler.shots[sha] = SHOTS / target / variant / f"{page}.png"
    print(f"serving http://localhost:{port}/")
    # Several browsers load the page's modules at once; the default backlog of 5 refuses some of them on Windows.
    server = http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler, bind_and_activate=False)
    server.request_queue_size = 128
    server.server_bind()
    server.server_activate()
    server.serve_forever()


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("command", choices=("build", "serve", "icon"))
    parser.add_argument("--port", type=int, default=8790)
    parser.add_argument("--gallery", type=Path, default=GALLERY, help="the `nsh package --target web` output")
    parser.add_argument("--out", type=Path, default=OUT, help="where the site is built")
    args = parser.parse_args()
    if args.command == "icon":
        from PIL import Image
        for path, inset in ICONS.items():
            path.parent.mkdir(exist_ok=True)
            canvas = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
            canvas.paste(mark(1024 - 2 * inset), (inset, inset))
            canvas.save(path)
            print(f"wrote {path.relative_to(ROOT)}")
    elif args.command == "serve":
        serve(args.port, args.out.resolve(), args.gallery.resolve())
    else:
        build(args.out.resolve(), args.gallery.resolve())


if __name__ == "__main__":
    main()
