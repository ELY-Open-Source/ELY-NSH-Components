"""Frame work time of the perf scenarios (PRD §9, A10, docs/perf.md): p95, p99 and dropped share per scenario, as JSON.
usage: python tools/perf.py --target T [--device D] [--serial S] [TEST ...]
"""
import argparse
import glob
import json
import math
import os
import re
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

import source

PERF = source.ROOT / "perf"
RESULTS = PERF / "results"
DEVICES = ("ios", "android", "macos", "windows", "omarchy")
TARGETS = ("windows", "macos", "linux", "ios", "android", "web")
FPS_TARGETS = {"windows", "macos", "linux", "ios"}
P95 = 8.33
P99 = 11.0
DROPPED = 0.01
MARK = re.compile(r"@@perf (?P<name>.+?)\s*$")
LINE = re.compile(r"nsh::perf fps (?P<fps>\d+)/(?P<hz>\d+) frame (?P<frame>[\d./]+) gap [\d./]+ over (?P<over>\d+)%")
HOST = "com.longbridge.nsh.host"
ADB_PORT = "5039"
POLL = 1.0
# `nsh test` builds the dev profile; measured builds are optimized as release builds are.
OPTIMIZED = {"CARGO_PROFILE_DEV_OPT_LEVEL": "3", "CARGO_PROFILE_DEV_DEBUG_ASSERTIONS": "false",
             "CARGO_PROFILE_DEV_OVERFLOW_CHECKS": "false"}
TRACE_CATEGORIES = ["devtools.timeline", "disabled-by-default-devtools.timeline.frame", "toplevel"]


def nearest(values, q):
    """The nearest-rank `q` quantile, as NSH's `Stat` takes it."""
    ordered = sorted(values)
    return ordered[max(1, math.ceil(len(ordered) * q)) - 1]


def exact(name, work, intervals):
    """A scenario's result from each frame's work and the refresh interval it had (ms)."""
    if not work:
        raise ValueError(f"{name}: no frames")
    return {"name": name, "frames": len(work), "exact": True, "p95": round(nearest(work, 0.95), 3),
            "p99": round(nearest(work, 0.99), 3),
            "dropped": round(sum(w > i for w, i in zip(work, intervals)) / len(work), 4)}


def bounded(name, lines):
    """A scenario's result from `--fps` lines: each line's 120-frame window bounds the frames it covers."""
    held = [(m, [float(v) for v in m["frame"].split("/")]) for m in lines]
    held = [(m, stat) for m, stat in held if stat[3] > 0]
    if not held:
        raise ValueError(f"{name}: no frames")
    return {"name": name, "frames": sum(int(m["fps"]) for m, _ in held), "exact": False,
            "p95": max(stat[2] for _, stat in held), "p99": max(stat[3] for _, stat in held),
            "dropped": max(int(m["over"]) for m, _ in held) / 100, "hz": int(held[-1][0]["hz"])}


def passes(result):
    return result["p95"] <= P95 and result["p99"] <= P99 and result["dropped"] < DROPPED


class Seconds:
    """`--fps` lines (desktops, iOS); the first line after the end mark covers the scenario's last second."""

    def __init__(self):
        self.name, self.lines, self.closing = None, [], False

    def start(self, name):
        self.name, self.lines, self.closing = name, [], False

    def line(self, text):
        if self.name and (m := LINE.search(text)):
            self.lines.append(m)
            if self.closing:
                return self.close()
        return None

    def stop(self):
        self.closing = True

    def close(self):
        if not self.name:
            return None
        result = bounded(self.name, self.lines)
        self.name = None
        return result


def framestats(text):
    """Android `dumpsys gfxinfo framestats` rows of normal frames, as dicts of their columns (ns)."""
    rows, header = [], None
    for line in text.splitlines():
        if line.startswith("Flags,"):
            header = line.rstrip(",").split(",")
        elif header and line[:1].isdigit():
            row = dict(zip(header, map(int, line.rstrip(",").split(","))))
            if row["Flags"] == 0:
                rows.append(row)
        elif line.startswith("---PROFILEDATA---") and rows:
            header = None
    return rows


def android_result(name, rows):
    """Work per frame: the UI thread's and the render thread's, less waiting for a buffer; interval: to the deadline."""
    if incomplete := [r["IntendedVsync"] for r in rows if r["FrameCompleted"] == 0]:
        raise ValueError(f"{name}: {len(incomplete)} frames not completed")
    work = [(r["SyncQueued"] - r["HandleInputStart"] + r["SwapBuffers"] - r["SyncStart"] - r["DequeueBufferDuration"]) / 1e6
            for r in rows]
    return exact(name, work, [(r["FrameDeadline"] - r["IntendedVsync"]) / 1e6 for r in rows])


class Android:
    """Frames polled from `dumpsys gfxinfo framestats`, which keeps the last 120."""

    def __init__(self, adb):
        self.adb, self.frames, self.name, self.done = adb, {}, None, threading.Event()

    def dump(self):
        out = subprocess.run(self.adb + ["shell", "dumpsys", "gfxinfo", HOST, "framestats"], capture_output=True,
                             text=True, check=True).stdout
        for row in framestats(out):
            self.frames[row["IntendedVsync"]] = row

    def poll(self):
        while not self.done.wait(POLL):
            self.dump()

    def start(self, name):
        subprocess.run(self.adb + ["shell", "dumpsys", "gfxinfo", HOST, "reset"], capture_output=True, check=True)
        self.name, self.frames, self.done = name, {}, threading.Event()
        self.thread = threading.Thread(target=self.poll, daemon=True)
        self.thread.start()

    def line(self, text):
        return None

    def stop(self):
        self.done.set()
        self.thread.join()
        self.dump()
        name, self.name = self.name, None
        return android_result(name, [self.frames[k] for k in sorted(self.frames)])

    def close(self):
        return None


def trace_result(name, events):
    """Work per frame on the page's main thread: its tasks within each `AnimationFrame`."""
    threads = {(e["pid"], e["tid"]): e["args"]["name"] for e in events if e.get("name") == "thread_name"}
    frames = [e for e in events if e.get("name") == "AnimationFrame" and e.get("ph") in ("b", "e")]
    if not frames:
        raise ValueError(f"{name}: no frames")
    pids = [e["pid"] for e in frames]
    page = max(set(pids), key=pids.count)
    spans, begin = [], None
    for e in sorted((e for e in frames if e["pid"] == page), key=lambda e: e["ts"]):
        if e["ph"] == "b":
            begin = e["ts"]
        elif begin is not None:
            spans.append((begin, e["ts"]))
            begin = None
    tasks = [(e["ts"], e["ts"] + e["dur"]) for e in events
             if e.get("pid") == page and e.get("ph") == "X" and e.get("name") == "ThreadControllerImpl::RunTask"
             and threads.get((e["pid"], e["tid"])) == "CrRendererMain"]
    work = [sum(max(0, min(end, te) - max(start, ts)) for ts, te in tasks if te > start and ts < end) / 1000
            for start, end in spans]
    gaps = sorted((b[0] - a[0]) / 1000 for a, b in zip(spans, spans[1:]))
    interval = gaps[len(gaps) // 2] if gaps else 1000 / 60
    return exact(name, work, [interval] * len(work))


class Web:
    """A Chrome trace of the browser `nsh test --target web` started, over its DevTools port."""

    def __init__(self, pid):
        self.pid, self.socket, self.name = pid, None, None

    def start(self, name):
        from websockets.sync.client import connect
        ports = glob.glob(os.path.join(tempfile.gettempdir(), f"nsh-test-browser-{self.pid}-*", "DevToolsActivePort"))
        if not ports:
            raise RuntimeError(f"{name}: no browser of nsh test (pid {self.pid}) found")
        port, path = Path(max(ports, key=os.path.getmtime)).read_text().split()[:2]
        self.socket = connect(f"ws://127.0.0.1:{port}{path}", max_size=None)
        self.call("Tracing.start", {"transferMode": "ReportEvents", "traceConfig": {"includedCategories": TRACE_CATEGORIES}})
        self.name = name

    def call(self, method, params=None):
        self.socket.send(json.dumps({"id": 1, "method": method, "params": params or {}}))
        while "id" not in (reply := json.loads(self.socket.recv())):
            pass
        if "error" in reply:
            raise RuntimeError(f"{method}: {reply['error']}")

    def line(self, text):
        return None

    def stop(self):
        self.socket.send(json.dumps({"id": 2, "method": "Tracing.end"}))
        events = []
        while (message := json.loads(self.socket.recv())).get("method") != "Tracing.tracingComplete":
            if message.get("method") == "Tracing.dataCollected":
                events += message["params"]["value"]
        self.socket.close()
        name, self.name = self.name, None
        return trace_result(name, events)

    def close(self):
        return None


def adb_for(serial):
    """adb on a server of its own, which sees emulators only: `nsh test` takes the first device it lists."""
    env = {"ANDROID_ADB_SERVER_PORT": ADB_PORT}
    listed = subprocess.run(["adb", "devices"], env={**os.environ, **env}, capture_output=True, text=True,
                            check=True).stdout
    devices = [line.split("\t")[0] for line in listed.splitlines()[1:] if line.endswith("\tdevice")]
    if devices != [serial]:
        raise RuntimeError(f"adb on port {ADB_PORT} lists {devices}, not only {serial}")
    return ["adb", "-P", ADB_PORT, "-s", serial], env


def measure(target, tests, serial):
    """Runs `tests` with `nsh test` on `target` and returns each scenario's result."""
    command = [source.nsh(), "-v", "test", *tests, "--target", target] + (["--fps"] if target in FPS_TARGETS else [])
    env = {**os.environ, **OPTIMIZED}
    if target == "android":
        adb, extra = adb_for(serial)
        env.update(extra)
    print("$", " ".join(command), file=sys.stderr, flush=True)
    proc = subprocess.Popen(command, cwd=source.ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, encoding="utf-8", errors="replace")
    collector = Seconds() if target in FPS_TARGETS else Android(adb) if target == "android" else Web(proc.pid)
    results, log = [], []
    for line in proc.stdout:
        log.append(line)
        if m := MARK.search(line):
            if m["name"] == "-":
                done = collector.stop()
            else:
                done = collector.close()
                collector.start(m["name"])
        else:
            done = collector.line(line)
        if done:
            results.append(done)
    if done := collector.close():
        results.append(done)
    if proc.wait() != 0:
        sys.stderr.write("".join(log[-40:]))
        raise RuntimeError(f"nsh test exited with {proc.returncode}")
    return results


def merge(path, device, target, results):
    """The report at `path` with `results` replacing scenarios of the same name."""
    report = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {"device": device, "scenarios": []}
    if report["device"] != device:
        raise ValueError(f"{path} is the report of {report['device']}")
    names = {r["name"] for r in results}
    scenarios = [s for s in report["scenarios"] if s["name"] not in names]
    scenarios += [{**r, "target": target, "pass": passes(r)} for r in results]
    return {"device": device, "scenarios": sorted(scenarios, key=lambda s: s["name"])}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--target", required=True, choices=TARGETS)
    parser.add_argument("--device", help="the report's device (default: the target; Omarchy: omarchy)")
    parser.add_argument("--serial", default="emulator-5554", help="the Android emulator")
    parser.add_argument("tests", nargs="*", help="scenario files (default: perf/*.test.ts)")
    args = parser.parse_args()
    tests = args.tests or [p.relative_to(source.ROOT).as_posix() for p in sorted(PERF.glob("*.test.ts"))]
    device = args.device or args.target
    results = measure(args.target, tests, args.serial)
    for r in results:
        print(f"{'PASS' if passes(r) else 'FAIL'}  {r['name']}: {r['frames']} 帧 p95 {r['p95']:.2f}ms p99 {r['p99']:.2f}ms "
              f"掉帧 {r['dropped']:.2%}{'' if r['exact'] else '（每秒窗口上界）'}")
    path = RESULTS / f"{device}.json"
    RESULTS.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(merge(path, device, args.target, results), ensure_ascii=False, indent=2) + "\n",
                    encoding="utf-8", newline="\n")
    print(f"报告：{path.relative_to(source.ROOT).as_posix()}")
    sys.exit(0 if results and all(passes(r) for r in results) else 1)


if __name__ == "__main__":
    main()
