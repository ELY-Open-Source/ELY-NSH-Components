"""Snapshots of every gallery page (A8, A9): six targets in the default theme, the web in every theme, light and dark.
usage: python tools/snapshots.py shoot --target T [--themes] [--jobs N]   on the machine that runs T; PNGs in .nsh/snapshots/T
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
BUCKET = "ely-nsh-snapshots"
SCHEMES = ("light", "dark")
# Cloudflare's API takes 1200 requests per user every 5 minutes; a bulk put past it stalls without an error.
BATCH, WINDOW, ATTEMPTS = 1000, 300, 3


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


def shoot(target, all_themes, serial, jobs):
    """Runs the snapshot test on `target`'s development host, `jobs` page groups at a time, into
    `.nsh/snapshots/<target>`; a failed group stops the run after the running ones end."""
    shutil.rmtree(RUN, ignore_errors=True)
    for folder in theme_folders() if all_themes else [default_folder()]:
        (RUN / folder).mkdir(parents=True)
    test = "snapshots themes" if all_themes else "snapshots default"
    env = {**os.environ, **perf.OPTIMIZED, **(perf.adb_for(serial)[1] if target == "android" else {})}

    def run(group):
        command = [str(source.nsh()), "test", TEST, "--target", target, "--filter", f"{test} {group}"]
        print(f"== {' '.join(command)}", flush=True)
        if subprocess.run(command, cwd=source.ROOT, env=env).returncode != 0:
            raise RuntimeError(f"snapshot test failed on {target}: group {group}")

    with ThreadPoolExecutor(jobs) as pool:
        for future in [pool.submit(run, g) for g in groups()]:
            future.result()
    out = SHOTS / target
    for folder in RUN.iterdir():
        shutil.rmtree(out / folder.name, ignore_errors=True)
        out.mkdir(parents=True, exist_ok=True)
        folder.rename(out / folder.name)
    shutil.rmtree(RUN)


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
    parser.add_argument("--jobs", type=int, default=1, help="page groups shot at once (the web: one browser each)")
    args = parser.parse_args()
    if args.action == "shoot":
        if not args.target:
            parser.error("shoot needs --target")
        if args.target == "linux" and args.jobs > 1:
            parser.error("linux shoots one window at a time: Hyprland tiles parallel windows to other sizes")
        shoot(args.target, args.themes, args.serial, args.jobs)
    else:
        publish()


if __name__ == "__main__":
    main()
