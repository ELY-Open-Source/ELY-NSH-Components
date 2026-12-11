"""Omarchy theme following (PRD §14 item 10, T65): sets official themes, light and dark, while the gallery follows; per switch
the time from `theme.name` written to the new colors shown, the frame work around it, the kept state and the theme errors,
as JSON in perf/results/omarchy-themes.json.
usage (on Omarchy): python tools/omarchy.py
"""
import json
import os
import re
import subprocess
import sys
import threading
from pathlib import Path

import perf
import source

THEMES = ["catppuccin", "catppuccin-latte", "gruvbox", "flexoki-light", "nord", "rose-pine"]
LIMIT_MS = 500
MIN_SWITCHES = 5
TEST = ".omarchy/follow.test.ts"
RESULT = perf.RESULTS / "omarchy-themes.json"
STATE = Path.home() / ".local" / "state" / "omarchy" / "current"
HOOK = Path.home() / ".config" / "omarchy" / "hooks" / "theme-set.d" / "90-ely-nsh-ui"
SHOWN = re.compile(r"switch (?P<i>\d+) at (?P<at>\d+)")
MODE = re.compile(r"ely::theme omarchy (?P<slug>[\w-]+) (?P<mode>dark|light)\s*$")
THEME_ERROR = re.compile(r"error\b.*ely::theme")
PASSED = re.compile(r"✓ .*omarchy: the app follows")


def report(themes, written, lines, code):
    """The acceptance record from the themes set, when each `theme.name` was written (ms), the test's lines and its exit."""
    shown = {int(m["i"]): int(m["at"]) for line in lines if (m := SHOWN.search(line))}
    modes = {m["slug"]: m["mode"] for line in lines if (m := MODE.search(line))}
    frames = {}
    collector = perf.Seconds()
    for line in lines:
        if m := perf.MARK.search(line):
            done = collector.stop() if m["name"] == "-" else collector.close()
            if m["name"] != "-":
                collector.start(m["name"])
        else:
            done = collector.line(line)
        if done:
            frames[done["name"]] = done
    if done := collector.close():
        frames[done["name"]] = done
    switches = []
    for i, (theme, at) in enumerate(zip(themes, written), 1):
        name = f"omarchy switch {i}"
        r = frames.get(name, {"name": name, "exact": True, "error": "no frame lines"})
        switches.append({"theme": theme, "mode": modes.get(theme), "ms": shown[i] - at if i in shown else None,
                         "frames": {**r, "pass": "error" not in r and perf.passes(r)}})
    return {"switches": switches, "state_kept": code == 0 and any(PASSED.search(line) for line in lines),
            "theme_errors": [line.strip() for line in lines if THEME_ERROR.search(line)]}


def failures(record):
    """What keeps `record` from passing item 10."""
    out = [f"{s['theme']}: {s['ms']} ms" for s in record["switches"] if s["ms"] is None or s["ms"] > LIMIT_MS]
    out += [f"{s['theme']}: {perf.describe(s['frames'])}" for s in record["switches"] if not s["frames"]["pass"]]
    modes = {s["mode"] for s in record["switches"]}
    if len(record["switches"]) < MIN_SWITCHES or not {"dark", "light"} <= modes:
        out.append(f"{len(record['switches'])} 次切换，明暗 {sorted(m for m in modes if m)}")
    if not record["state_kept"]:
        out.append("测试未通过：状态未保持或未跟随")
    out += record["theme_errors"]
    return out


def main():
    if HOOK.exists():
        sys.exit(f"hook file present before the test: {HOOK}")
    start = (STATE / "theme.name").read_text().strip()
    if start in THEMES:
        sys.exit(f"the current theme {start} is one of {THEMES}: set another first, each switch must change the colors")
    themes = THEMES + [start]
    command = [source.nsh(), "-v", "test", TEST, "--target", "linux", "--fps"]
    print("$", " ".join(command), file=sys.stderr, flush=True)
    proc = subprocess.Popen(command, cwd=source.ROOT, env={**os.environ, **perf.OPTIMIZED}, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
    lines, marks = [], threading.Semaphore(0)

    def read():
        for line in proc.stdout:
            lines.append(line)
            if (m := perf.MARK.search(line)) and m["name"] != "-":
                marks.release()
        marks.release()

    reader = threading.Thread(target=read)
    reader.start()
    written = []
    for theme in themes:
        marks.acquire()
        if proc.poll() is not None:
            break
        subprocess.run(["omarchy-theme-set", theme], check=True, capture_output=True)
        written.append(round((STATE / "theme.name").stat().st_mtime * 1000))
        print(f"set {theme}", file=sys.stderr, flush=True)
    code = proc.wait()
    reader.join()
    if code:
        sys.stderr.write("".join(lines[-40:]))
    record = report(themes[:len(written)], written, lines, code)
    RESULT.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    for s in record["switches"]:
        print(f"{s['theme']} {s['mode']} {s['ms']} ms; {perf.describe(s['frames'])}")
    for f in failures(record):
        print(f"FAIL {f}")
    sys.exit(1 if failures(record) or HOOK.exists() else 0)


if __name__ == "__main__":
    main()
