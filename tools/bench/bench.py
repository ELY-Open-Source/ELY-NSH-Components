#!/usr/bin/env python3
"""Frame-time benchmark of NSH demos on real hosts, judged as TASKS.md A24 defines."""

from __future__ import annotations

import argparse
import itertools
import json
import math
import os
import re
import statistics
import subprocess
import sys
import threading
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
NSH = ROOT / ".tools" / "nsh" / "bin" / ("nsh.exe" if os.name == "nt" else "nsh")
PERF_TARGETS = ("linux", "macos", "windows", "ios")
TOUCH_TARGETS = ("ios", "android")
DESKTOP_SIZE = {"width": 1200, "height": 800}
BUDGET_MS = 1000 / 120
LIMIT_PCT = 1.0
WINDOW = 120
POLL_S = 0.5
MARK = re.compile(r"@@bench (start|end)\b")
PERF = re.compile(r"fps (\d+)/(\d+) frame ([\d./]+) gap ([\d./]+) over \d+%")
TOP = re.compile(r"topResumedActivity=\S+ \S+ (\S+)/")
VSYNC = re.compile(r"mActiveSfDisplayMode=.*?vsyncRate=([\d.]+)")
# The dev hosts build the app's crates unoptimized; measure them as a release build runs.
OPTIMIZED = {
    "CARGO_PROFILE_DEV_OPT_LEVEL": "3",
    "CARGO_PROFILE_DEV_DEBUG": "0",
    "CARGO_PROFILE_DEV_DEBUG_ASSERTIONS": "false",
    "CARGO_PROFILE_DEV_OVERFLOW_CHECKS": "false",
    "CARGO_TARGET_DIR": str(ROOT / "target" / "bench"),
}


def log(message: str) -> None:
    print(f"bench: {message}", file=sys.stderr, flush=True)


def percentile(values: list[float], p: float) -> float:
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, max(0, math.ceil(p / 100 * len(ordered)) - 1))]


def maybe_over(printed_ms: float) -> bool:
    """NSH prints milliseconds to 0.01: 8.33 may stand for a frame just over the 120 Hz budget."""
    return printed_ms >= 8.33


def surely_over(printed_ms: float) -> bool:
    return printed_ms >= 8.34


def adb(*args: str) -> str:
    done = subprocess.run(["adb", *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
    if done.returncode != 0:
        raise RuntimeError(f"adb {' '.join(args)} failed: {done.stderr.strip()}")
    return done.stdout


def display_hz() -> int:
    found = VSYNC.search(adb("shell", "dumpsys display | grep -m1 mActiveSfDisplayMode"))
    if not found:
        raise RuntimeError("no active display mode in dumpsys display")
    return round(float(found.group(1)))


def test_source(entry: str, steps: str, target: str) -> str:
    options = "" if target in TOUCH_TARGETS else ", " + json.dumps(DESKTOP_SIZE)
    return (
        'import { open, test } from "nsh/test";\n\n'
        "const mark = (name: string) => console.log(`@@bench ${name}`);\n\n"
        'test("bench", async () => {\n'
        f"  const app = await open({json.dumps(entry)}{options});\n"
        "  await app.wait(1500);\n"
        f"  {{ {steps} }}\n"
        '  mark("start");\n'
        "  await app.wait(500);\n"
        f"  {{ {steps} }}\n"
        "  await app.wait(300);\n"
        '  mark("end");\n'
        "  await app.wait(2000);\n"
        "}, 600_000);\n"
    )


def over_at_most(line: dict) -> int:
    """Frames over budget in the line's window: NSH's p50 and p95 are nearest-rank (perf.rs `Stat::of`)."""
    _, p50, p95, top = line["frame"]
    return 0 if not maybe_over(top) else 6 if not maybe_over(p95) else 60 if not maybe_over(p50) else WINDOW


def over_at_least(line: dict) -> int:
    """Frames over budget in a full 120-frame window."""
    _, p50, p95, top = line["frame"]
    return 61 if surely_over(p50) else 7 if surely_over(p95) else 1 if surely_over(top) else 0


def frames_at_least(line: dict) -> float:
    """Frames in the line's last second: `fps` is (n - 1) over the span from its first frame to now (perf.rs `snapshot`)."""
    if line["fps"] == 0:
        return 0.0
    if not line["shown_before"]:
        return 2.0
    # An earlier frame is in the window, so the second's first frame came at most the window's longest gap into it.
    span = max(0.0, 1 - (line["gap"][3] + 0.01) / 1000)
    return min(float(WINDOW), max(2.0, 1 + (line["fps"] - 0.5) * span))


class PerfReadings:
    """The host's `nsh::perf` lines from the start mark through the first line after the end mark (A24)."""

    def __init__(self, hz: int | None) -> None:
        self.state = "before"
        self.lines: list[dict] = []
        self.shown = False
        self.hz = hz

    def mark(self, name: str) -> None:
        self.state = {"start": "during", "end": "tail"}[name]

    def line(self, raw: str) -> None:
        found = PERF.search(raw)
        if not found or self.state == "done":
            return
        fps, hz, frame, gap = found.groups()
        if self.state != "before":
            self.lines.append({
                "fps": int(fps),
                "hz": int(hz),
                "frame": [float(v) for v in frame.split("/")],
                "gap": [float(v) for v in gap.split("/")],
                "shown_before": self.shown,
            })
            if self.state == "tail":
                self.state = "done"
        self.shown |= int(fps) > 0

    def result(self) -> dict:
        if self.state != "done":
            raise RuntimeError("no perf line after the end mark: the last frames are unaccounted for")
        reported = max(l["hz"] for l in self.lines)
        hz = self.hz or reported
        if max(l["fps"] for l in self.lines) > hz + 1:
            raise RuntimeError(f"frames come faster than {hz} Hz: give the display's rate with --hz")
        low = [frames_at_least(l) for l in self.lines]
        if not sum(low):
            raise RuntimeError(f"no frames drawn between the marks ({len(self.lines)} perf lines)")
        # Lines come a second apart, so at most a second of refreshes lies between two of them.
        high = self.lines[0]["fps"] + 1.5 + (len(self.lines) - 1) * (hz + 3)
        upper = sum(over_at_most(l) for l in self.lines)
        lower = max((over_at_least(l) for l, seen in zip(self.lines, itertools.accumulate(low)) if seen >= WINDOW),
                    default=0)
        upper_pct = 100 * upper / sum(low)
        lower_pct = 100 * lower / high
        covered = hz + 3 <= WINDOW
        verdict = ("pass" if covered and upper_pct < LIMIT_PCT else "fail" if lower_pct >= LIMIT_PCT
                   else "undecided")
        moving = [l["gap"][1] for l in self.lines if l["fps"] > 0 and l["gap"][1] > 0]
        return {
            "source": "nsh --fps",
            "lines": len(self.lines),
            "frames": [math.floor(sum(low)), math.ceil(high)],
            "hz": hz,
            "reported_hz": reported,
            "moving_fps": round(1000 / statistics.median(moving), 1) if moving else 0.0,
            "worst_window_p95_ms": max(l["frame"][2] for l in self.lines),
            "max_ms": max(l["frame"][3] for l in self.lines),
            "over_budget_pct": [round(lower_pct, 2), round(upper_pct, 2)],
            "windows_cover": covered,
            "verdict": verdict,
        }


class AndroidReadings:
    """HWUI's per-frame stats of the app between the marks: polled framestats rows and the gfxinfo summary."""

    def __init__(self) -> None:
        self.package = ""
        self.rows: dict[tuple[int, int], dict] = {}
        self.summary = ""
        self.started = 0.0
        self.seconds = 0.0
        self.polling = threading.Event()
        self.poller: threading.Thread | None = None

    def mark(self, name: str) -> None:
        if name == "start":
            found = TOP.search(adb("shell", "dumpsys activity activities | grep -m1 topResumedActivity"))
            if not found:
                raise RuntimeError("no resumed activity on the device")
            self.package = found.group(1)
            adb("shell", "dumpsys", "gfxinfo", self.package, "reset")
            self.started = time.monotonic()
            self.polling.set()
            self.poller = threading.Thread(target=self.poll, daemon=True)
            self.poller.start()
        else:
            self.seconds = time.monotonic() - self.started
            self.polling.clear()
            if self.poller:
                self.poller.join()
            self.collect()
            self.summary = adb("shell", "dumpsys", "gfxinfo", self.package)

    def line(self, raw: str) -> None:
        return

    def poll(self) -> None:
        while self.polling.is_set():
            self.collect()
            time.sleep(POLL_S)

    def collect(self) -> None:
        blocks = adb("shell", "dumpsys", "gfxinfo", self.package, "framestats").split("---PROFILEDATA---")[1::2]
        for block in blocks:
            lines = [l.strip().rstrip(",") for l in block.strip().splitlines() if l.strip()]
            names = lines[0].split(",")
            for row in lines[1:]:
                values = dict(zip(names, (int(v) for v in row.split(","))))
                self.rows[(values["IntendedVsync"], values["SyncQueued"])] = values

    def result(self) -> dict:
        rows = [r for r in self.rows.values() if r["Flags"] == 0 and r["HandleInputStart"] > 0]
        if not rows:
            raise RuntimeError(f"no frames of {self.package} between the marks")
        ui = [(r["SyncQueued"] - r["HandleInputStart"]) / 1e6 for r in rows]
        janky = re.search(r"Janky frames: (\d+) \(([\d.]+)%\)", self.summary)
        total = re.search(r"Total frames rendered: (\d+)", self.summary)
        if not (janky and total):
            raise RuntimeError(f"unreadable gfxinfo for {self.package}: {self.summary[:400]}")
        over_pct = 100 * sum(1 for t in ui if t > BUDGET_MS) / len(ui)
        janky_pct = float(janky.group(2))
        return {
            "source": "gfxinfo framestats",
            "package": self.package,
            "seconds": round(self.seconds, 1),
            "frames": int(total.group(1)),
            "hz": round(1e9 / statistics.median(r["FrameInterval"] for r in rows)),
            "p95_ms": round(percentile(ui, 95), 2),
            "p99_ms": round(percentile(ui, 99), 2),
            "over_budget_pct": round(over_pct, 2),
            "drop_pct": janky_pct,
            "verdict": "pass" if over_pct < LIMIT_PCT and janky_pct < LIMIT_PCT else "fail",
        }


def run_scenario(app: Path, scenario: dict, target: str, env: dict, hz: int | None) -> dict:
    work = app / ".nsh" / "bench"
    work.mkdir(parents=True, exist_ok=True)
    slug = re.sub(r"[^a-z0-9]+", "-", scenario["name"].lower()).strip("-")
    test = work / f"{slug}.test.ts"
    test.write_text(test_source(f"../../{scenario['entry']}", scenario["steps"], target), encoding="utf-8")
    readings = AndroidReadings() if target == "android" else PerfReadings(hz)
    command = [str(NSH), "-v", "test", str(test), "--target", target]
    if target in PERF_TARGETS:
        command.append("--fps")
    log(f"{scenario['name']} on {target}: {' '.join(command)}")
    transcript = []
    proc = subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL,
                            text=True, encoding="utf-8", errors="replace", env=env, cwd=ROOT)
    assert proc.stdout
    for raw in proc.stdout:
        transcript.append(raw)
        if found := MARK.search(raw):
            readings.mark(found.group(1))
        else:
            readings.line(raw)
    code = proc.wait()
    (work / f"{slug}-{target}.log").write_text("".join(transcript), encoding="utf-8")
    if isinstance(readings, AndroidReadings):
        (work / f"{slug}-{target}-frames.json").write_text(json.dumps(list(readings.rows.values())), encoding="utf-8")
    if code != 0:
        raise RuntimeError(f"nsh test exited with {code}; log: {work / f'{slug}-{target}.log'}")
    return {"name": scenario["name"], "component": scenario["component"], **readings.result()}


def measure(args: argparse.Namespace) -> int:
    suite = json.loads(Path(args.suite).read_text(encoding="utf-8"))
    app = ROOT / suite["app"]
    env = {**os.environ, **OPTIMIZED}
    chosen = [s for s in suite["scenarios"] if not args.only or s["component"] in args.only.split(",")]
    on_device = args.target in ("android", "web")
    if on_device and args.hz:
        raise SystemExit("--hz corrects nsh --fps readings; android and web read the display's rate themselves")
    scale = adb("shell", "settings", "get", "global", "animator_duration_scale").strip() if on_device else ""
    if on_device and scale != "1.0":
        log(f"animator_duration_scale is {scale}, which reports reduced motion: 1 for the run")
        adb("shell", "settings", "put", "global", "animator_duration_scale", "1")
    try:
        if args.target == "web":
            import web

            log(f"packaging {suite['app']} for the web")
            subprocess.run([str(NSH), "package", str(app), "--target", "web"], cwd=ROOT, env=env, check=True)
            name = json.loads((app / "nsh.json").read_text(encoding="utf-8"))["name"]
            results = web.measure(ROOT / ".nsh" / "out" / name, chosen, adb, display_hz, log)
        else:
            results = []
            for scenario in chosen:
                results.append(run_scenario(app, scenario, args.target, env, args.hz))
                log(json.dumps(results[-1]))
    finally:
        if on_device and scale != "1.0":
            adb("shell", "settings", "put", "global", "animator_duration_scale", scale)
            log(f"animator_duration_scale restored to {scale}")
    for result in results:
        log(f"{result['name']}: {result['verdict']}")
    name = f"{args.target}-{args.tag}" if args.tag else args.target
    out = ROOT / "docs" / "perf" / f"{suite['suite']}-{name}.json"
    out.parent.mkdir(parents=True, exist_ok=True)
    record = {"suite": suite["suite"], "target": name, "device": args.device, "note": args.note,
              "date": time.strftime("%Y-%m-%d"), "scenarios": results}
    out.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    log(f"wrote {out}")
    return 0


def cells(s: dict) -> list[str]:
    """Hz, frames, p95, p99, frames over 8.33 ms and drops as A24 states them for the reading's source."""
    if s["source"] == "nsh --fps":
        low, high = s["over_budget_pct"]
        over = f"{low:.2f}–{high:.2f}%" + ("" if s["windows_cover"] else ", windows do not cover")
        return [str(s["hz"]), "{}–{}".format(*s["frames"]), f"{s['worst_window_p95_ms']:.2f} (worst window)",
                f"≤ {s['max_ms']:.2f}", over, "—"]
    if s["source"] == "gfxinfo framestats":
        return [str(s["hz"]), str(s["frames"]), f"{s['p95_ms']:.2f}", f"{s['p99_ms']:.2f}",
                f"{s['over_budget_pct']:.2f}%", f"{s['drop_pct']:.2f}% janky"]
    return [str(s["hz"]), str(s["frames"]), "—", "—", "—", f"{s['drop_pct']:.2f}% dropped"]


def report(args: argparse.Namespace) -> int:
    perf = ROOT / "docs" / "perf"
    records = [json.loads(p.read_text(encoding="utf-8")) for p in sorted(perf.glob(f"{args.name}-*.json"))]
    if not records:
        raise SystemExit(f"no readings in {perf} for {args.name}")
    rows = [f"- {rec['target']}: {rec['device']}, {rec['date']}. {rec['note']}" for rec in records] + [
        "",
        "| Target | Scenario | Hz | Frames | Frame p95 (ms) | Frame p99 (ms) | Over 8.33 ms | Drops | Verdict |",
        "|---|---|---:|---:|---:|---:|---:|---:|---|",
    ]
    for rec in records:
        for s in rec["scenarios"]:
            rows.append(f"| {rec['target']} | {s['name']} | " + " | ".join(cells(s)) + f" | {s['verdict']} |")
    out = perf / f"{args.name}.md"
    out.write_text(f"# {args.name}\n\n" + "\n".join(rows) + "\n", encoding="utf-8")
    log(f"wrote {out}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    run = sub.add_parser("measure")
    run.add_argument("suite", help="the scenario file, e.g. tools/bench/gate.json")
    run.add_argument("--target", required=True, choices=PERF_TARGETS + ("android", "web"))
    run.add_argument("--device", required=True, help="the device measured, e.g. 'Pixel 8 Pro'")
    run.add_argument("--note", default="", help="renderer, display, build facts the readings depend on")
    run.add_argument("--only", help="comma-separated components")
    run.add_argument("--hz", type=int, help="the display's refresh rate where the platform reports another")
    run.add_argument("--tag", help="a suffix for the record, e.g. 60hz, when one target is measured twice")
    run.set_defaults(func=measure)
    rep = sub.add_parser("report")
    rep.add_argument("name", help="the suite name, e.g. gate")
    rep.set_defaults(func=report)
    args = parser.parse_args()
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
