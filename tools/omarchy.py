"""Omarchy theme following (PRD §14 item 10, T65): sets official themes, light and dark, while the gallery follows; per switch
the time from `theme.name` written to the new colors shown, Omarchy's mode and the one the title's ink shows, the frame work
around it, the kept state and the theme errors, as JSON in perf/results/omarchy-themes.json; the test's lines in LOG.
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
LOG = source.ROOT / ".nsh" / "omarchy" / "test.log"
STATE = Path.home() / ".local" / "state" / "omarchy" / "current"
HOOK = Path.home() / ".config" / "omarchy" / "hooks" / "theme-set.d" / "90-ely-nsh-ui"
SHOWN = re.compile(r"switch (?P<i>\d+) at (?P<at>\d+): title #(?P<ink>[0-9a-fA-F]{6})")
THEME_ERROR = re.compile(r"error\b.*ely::theme")
PASSED = re.compile(r"✓ .*omarchy: the app follows")


def mode(ink):
    """The mode text in `ink` (`rrggbb`) is drawn for: light ink (relative luminance over 0.179, where black and white
    contrast with it alike) is dark mode's."""
    channel = lambda c: c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = (channel(int(ink[i:i + 2], 16) / 255) for i in (0, 2, 4))
    return "dark" if 0.2126 * r + 0.7152 * g + 0.0722 * b > 0.179 else "light"


def report(themes, written, modes, lines, code):
    """The acceptance record from the themes set, when each `theme.name` was written (ms), Omarchy's mode of each, the
    test's lines and its exit."""
    shown = {int(m["i"]): (int(m["at"]), mode(m["ink"])) for line in lines if (m := SHOWN.search(line))}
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
    for i, (theme, at, set_mode) in enumerate(zip(themes, written, modes), 1):
        name = f"omarchy switch {i}"
        r = frames.get(name, {"name": name, "exact": True, "error": "no frame lines"})
        seen, ink = shown.get(i, (None, None))
        switches.append({"theme": theme, "mode": set_mode, "shown": ink, "ms": seen - at if seen else None,
                         "frames": {**r, "pass": "error" not in r and perf.passes(r)}})
    return {"switches": switches, "state_kept": code == 0 and any(PASSED.search(line) for line in lines),
            "theme_errors": [line.strip() for line in lines if THEME_ERROR.search(line)]}


def failures(record):
    """What keeps `record` from passing item 10."""
    out = [f"{s['theme']}: {s['ms']} ms" for s in record["switches"] if s["ms"] is None or s["ms"] > LIMIT_MS]
    out += [f"{s['theme']}: {s['mode']}，应用显示 {s['shown']}" for s in record["switches"] if s["shown"] != s["mode"]]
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
    written, modes = [], []
    for theme in themes:
        marks.acquire()
        if proc.poll() is not None:
            break
        subprocess.run(["omarchy-theme-set", theme], check=True, capture_output=True)
        written.append(round((STATE / "theme.name").stat().st_mtime * 1000))
        modes.append(subprocess.run(["omarchy-theme-color", "mode"], check=True, capture_output=True, text=True).stdout.strip())
        print(f"set {theme}", file=sys.stderr, flush=True)
    code = proc.wait()
    reader.join()
    LOG.write_text("".join(lines), encoding="utf-8")
    if code:
        sys.stderr.write("".join(lines[-40:]))
    record = report(themes[:len(written)], written, modes, lines, code)
    RESULT.write_text(json.dumps(record, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    for s in record["switches"]:
        print(f"{s['theme']} {s['mode']}/{s['shown']} {s['ms']} ms; {perf.describe(s['frames'])}")
    for f in failures(record):
        print(f"FAIL {f}")
    sys.exit(1 if failures(record) or HOOK.exists() else 0)


if __name__ == "__main__":
    main()
