"""Snapshots of every gallery page (A8, A9): six targets in the default theme, the web in every theme, light and dark.
usage: python tools/snapshots.py shoot --target T [--themes] [--jobs N] [--pages NNNN,...]
       python tools/snapshots.py publish                       hash .nsh/snapshots/*, upload new PNGs to R2, write snapshots/index.json
"""
import argparse
import copy
import hashlib
import json
import os
import shutil
import struct
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

import perf
import source

TARGETS = ("ios", "android", "macos", "windows", "linux", "web")
SHOTS = source.ROOT / ".nsh" / "snapshots"
RUN = SHOTS / "run"
INDEX = source.ROOT / "snapshots" / "index.json"
TEST = ".snapshots/shoot.test.ts"
WEB_GALLERY = source.ROOT / ".nsh" / "site" / "ELY NSH UI GALLERY"
WEB_SCRIPT = source.ROOT / "tools" / "shoot_web.mjs"
BUCKET = "ely-nsh-snapshots"
SCHEMES = ("light", "dark")
# Cloudflare's API takes 1200 requests per user every 5 minutes; a bulk put past it stalls without an error.
BATCH, WINDOW, ATTEMPTS = 1000, 300, 3
# The first X display of the Linux runs: each page group has a virtual one of its own.
DISPLAY = 120
# The iOS snapshots' simulator: every published one is its 1206x2622.
IPHONE = "iPhone 17"


def themes():
    return json.loads((source.ROOT / "themes" / "index.json").read_text(encoding="utf-8"))


def default_folder():
    return f"{themes()[0]['id']}-light"


def theme_folders():
    return [f"{t['id']}-{scheme}" for scheme in SCHEMES for t in themes()]


def groups():
    """The page groups one `nsh test` shoots: the pages by their number's first two digits."""
    manifest = json.loads((source.ROOT / "manifest.json").read_text(encoding="utf-8"))
    return sorted({r["number"][:2] for r in manifest if r["demo"]})


def shoot_web(all_themes, jobs, pages=None):
    """Shoots web snapshots from the packaged WASM gallery via Playwright Chrome (workaround for L35)."""
    if not (WEB_GALLERY / "index.html").exists():
        raise RuntimeError(f"packaged web gallery missing at {WEB_GALLERY}; run `nsh package --target web -o .nsh/site` first")
    command = ["node", str(WEB_SCRIPT), "--gallery", str(WEB_GALLERY), "--out", str(RUN), "--jobs", str(jobs)]
    if all_themes:
        command.append("--themes")
    if pages:
        command += ["--pages", ",".join(pages)]
    print(f"== {' '.join(command)}", flush=True)
    if subprocess.run(command, cwd=source.ROOT).returncode != 0:
        raise RuntimeError("web snapshot script failed")


def shoot(target, all_themes, serial, jobs, pages=None):
    """Runs snapshot capture for `target` into `.nsh/snapshots/<target>`; web uses the packaged WASM gallery (L35)."""
    if all_themes and target != "web":
        raise ValueError("only the web is shot in every theme")
    shutil.rmtree(RUN, ignore_errors=True)
    for folder in theme_folders() if all_themes else [default_folder()]:
        (RUN / folder).mkdir(parents=True)
    whole = False
    try:
        if target == "web":
            shoot_web(all_themes, jobs, pages)
        else:
            shoot_native(target, serial, jobs, pages)
        whole = not pages
    finally:
        keep(target, whole)


def keep(target, whole):
    """Moves the run's PNGs to `.nsh/snapshots/<target>`: over the old ones, or in their place after a `whole` run."""
    for folder in RUN.iterdir():
        dest = SHOTS / target / folder.name
        if whole:
            shutil.rmtree(dest, ignore_errors=True)
        dest.mkdir(parents=True, exist_ok=True)
        for png in folder.glob("*.png"):
            shutil.copy2(png, dest / png.name)
    shutil.rmtree(RUN)


def shoot_native(target, serial, jobs, pages):
    """Shoots the default theme with `nsh test`, `jobs` page groups at once."""
    test = "snapshots wide" if target == "linux" else "snapshots default"
    env = {**os.environ, **perf.OPTIMIZED, **(perf.adb_for(serial)[1] if target == "android" else {})}
    if target == "linux":
        env["GDK_BACKEND"] = "x11"
    filters = [f"{test} {p}" for p in pages] if pages else [f"{test} {g}" for g in groups()]

    def run(display, flt):
        command = [str(source.nsh()), "test", TEST, "--target", target, "--filter", flt]
        if target == "ios":
            command += ["--device", IPHONE, "--headless"]
        if target == "linux":
            command = ["xvfb-run", "-n", str(display), "-s", "-screen 0 1920x1080x24", *command]
        print(f"== {' '.join(command)}", flush=True)
        if subprocess.run(command, cwd=source.ROOT, env=env).returncode != 0:
            raise RuntimeError(f"snapshot test failed on {target}: {flt}")

    with ThreadPoolExecutor(jobs) as pool:
        for future in [pool.submit(run, n, f) for n, f in enumerate(filters, DISPLAY)]:
            future.result()


def collect(index):
    """`index` with the PNGs under `.nsh/snapshots/<target>/<theme>-<scheme>/<number>.png`; the new files by hash.
    Stops when the PNGs of one folder differ in size."""
    fresh = {}
    for target in TARGETS:
        for folder in sorted(p for p in (SHOTS / target).glob("*") if p.is_dir()):
            sizes = {}
            for png in sorted(folder.glob("*.png")):
                if not png.stem.isdigit():
                    raise RuntimeError(f"{png} is not named by component number")
                data = png.read_bytes()
                sizes.setdefault(struct.unpack(">II", data[16:24]), png.stem)
                sha = hashlib.sha256(data).hexdigest()
                index.setdefault(png.stem, {}).setdefault(target, {})[folder.name] = sha
                fresh[sha] = png
            if len(sizes) > 1:
                raise RuntimeError(f"{target}/{folder.name} mixes PNG sizes: "
                                   + ", ".join(f"{w}x{h} ({page})" for (w, h), page in sizes.items()))
    return index, fresh


def upload(fresh):
    """Puts each PNG in R2 under its hash with one `wrangler r2 bulk put`, `ATTEMPTS` tries a `WINDOW` apart (past
    the limit Cloudflare answers puts with 502); the last failed try stops the run. Returns when the last try began."""
    pairs = SHOTS / "upload.json"
    pairs.write_text(json.dumps([{"key": f"{sha}.png", "file": str(png)} for sha, png in fresh.items()]),
                     encoding="utf-8")
    command = ["npx", "--yes", "wrangler", "r2", "bulk", "put", BUCKET, "--filename", str(pairs),
               "--content-type", "image/png", "--remote", "--force"]
    for attempt in range(1, ATTEMPTS + 1):
        print(f"uploading {len(fresh)} PNGs, try {attempt} of {ATTEMPTS}", flush=True)
        began = time.monotonic()
        done = subprocess.run(command, cwd=source.ROOT, shell=sys.platform == "win32")
        if done.returncode == 0 or attempt == ATTEMPTS:
            break
        print(f"try {attempt} failed: wrangler r2 bulk put exited {done.returncode}", flush=True)
        rest(began)
    pairs.unlink()
    if done.returncode != 0:
        raise RuntimeError(f"upload failed: wrangler r2 bulk put exited {done.returncode}")
    return began


def rest(began):
    time.sleep(max(0.0, WINDOW - (time.monotonic() - began)))


def write(index, old, uploaded):
    """`snapshots/index.json`: each shot's new PNG once it is in R2, its `old` PNG until then."""
    kept = {}
    for page, targets in index.items():
        for target, folders in targets.items():
            for folder, sha in folders.items():
                if sha not in uploaded:
                    sha = old.get(page, {}).get(target, {}).get(folder)
                if sha:
                    kept.setdefault(page, {}).setdefault(target, {})[folder] = sha
    INDEX.parent.mkdir(exist_ok=True)
    INDEX.write_text(json.dumps(dict(sorted(kept.items())), indent=1, sort_keys=True) + "\n", encoding="utf-8",
                     newline="\n")
    print(f"wrote {INDEX.relative_to(source.ROOT).as_posix()}: {len(kept)} pages", flush=True)


def publish():
    """Uploads the new PNGs `BATCH` at a time, one bulk put per `WINDOW`, and writes the index after each batch."""
    old = json.loads(INDEX.read_text(encoding="utf-8")) if INDEX.exists() else {}
    uploaded = {sha for targets in old.values() for folders in targets.values() for sha in folders.values()}
    index, fresh = collect(copy.deepcopy(old))
    todo = [(sha, png) for sha, png in fresh.items() if sha not in uploaded]
    for start in range(0, len(todo), BATCH):
        batch = dict(todo[start:start + BATCH])
        began = upload(batch)
        uploaded |= batch.keys()
        write(index, old, uploaded)
        print(f"{start + len(batch)} of {len(todo)} uploaded", flush=True)
        if start + BATCH < len(todo):
            rest(began)
    write(index, old, uploaded)


def missing(manifest, index):
    """Pages lacking a default-theme snapshot on a target, or a web snapshot in a theme (CI checks 4 and 6)."""
    targets, styled = [], []
    for record in (r for r in manifest if r["demo"]):
        shots = index.get(record["number"], {})
        lacks = [t for t in TARGETS if default_folder() not in shots.get(t, {})]
        if lacks:
            targets.append(f"{record['number']} {record['name']} 缺 {'、'.join(lacks)} 快照")
        absent = [f for f in theme_folders() if f not in shots.get("web", {})]
        if absent:
            styled.append(f"{record['number']} {record['name']} 缺 {len(absent)} 个主题快照，首个 {absent[0]}")
    return targets, styled


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("action", choices=("shoot", "publish"))
    parser.add_argument("--target", choices=TARGETS)
    parser.add_argument("--themes", action="store_true", help="every theme, light and dark (the web)")
    parser.add_argument("--serial", default="emulator-5554", help="the Android emulator")
    parser.add_argument("--jobs", type=int, default=1, help="page groups shot at once (the web: parallel browser contexts)")
    parser.add_argument("--pages", help="optional comma-separated component numbers to shoot and merge (e.g. 0001,1156)")
    args = parser.parse_args()
    if args.action == "shoot":
        if not args.target:
            parser.error("shoot needs --target")
        pages = [p.strip() for p in args.pages.split(",") if p.strip()] if args.pages else None
        shoot(args.target, args.themes, args.serial, args.jobs, pages)
    else:
        publish()


if __name__ == "__main__":
    main()
