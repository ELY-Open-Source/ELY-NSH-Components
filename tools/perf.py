"""Frame work time of the perf scenarios (PRD §9, A10, docs/perf.md): p95, p99 and dropped share per scenario, as JSON.
usage: python tools/perf.py --target T [--device D] [--serial S] [TEST ...]
"""
import argparse
import glob
import json
import math
import os
import re
import socket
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
# Frames each `--fps` line's statistics cover (NSH `PerfMonitor` CAPACITY).
WINDOW = 120
MARK = re.compile(r"@@perf (?P<name>.+?)\s*$")
FAILED = re.compile(r"✗ \S+ › (?P<name>\d{4} [^:]+):")
SCENARIO = re.compile(r'measure\(app, "([^"]+)"')
# In the name of every scenario's test (`0001 Button: presses`) and of no other test of the app.
SCENARIO_TEST = ": "
LINE = re.compile(r"nsh::fps fps (?P<fps>\d+)/(?P<hz>\d+) frame (?P<frame>[\d./]+) gap (?P<gap>[\d./]+) over (?P<over>\d+)%")
HOST = "com.longbridge.nsh.host"
ADB_PORT = "5039"
POLL = 1.0
# `nsh test` builds the dev profile; measured builds are optimized as release builds are.
OPTIMIZED = {"CARGO_PROFILE_DEV_OPT_LEVEL": "3", "CARGO_PROFILE_DEV_DEBUG_ASSERTIONS": "false",
             "CARGO_PROFILE_DEV_OVERFLOW_CHECKS": "false", "CARGO_PROFILE_WEB_DEV_STRIP": "debuginfo", "CARGO_INCREMENTAL": "0"}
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


def over(stat, limit):
    """Frames of a `--fps` line's window (mean/p50/p95/max) over `limit`, at most: none under its max; at most the
    5% above its p95 when that is within the limit; else all."""
    return 0 if stat[3] <= limit else WINDOW - math.ceil(WINDOW * 0.95) if stat[2] <= limit else WINDOW


def allowed(frames, q):
    """Frames over a limit that still leave the nearest-rank `q` quantile of `frames` frames within it."""
    return frames - math.ceil(frames * q)


def bounded(name, lines):
    """A scenario's result from the `--fps` lines from its start mark to the first after its end mark. Lines come a
    second apart (NSH `fps.rs` PERIOD) and each covers the last WINDOW frames; a line's fps is its estimate of the
    frames since the line before. From the last line back, each chosen line is the earliest whose frames since it the
    chosen window still holds, so the chosen windows cover every frame of the scenario. Every frame over a limit in
    them counts against the scenario, the frames before its start mark included, at most the scenario's frames; the
    scenario's frames are the fps of its lines after the first."""
    stats = [(int(m["fps"]), [float(v) for v in m["frame"].split("/")], int(m["over"])) for m in lines]
    if full := [k for k, (fps, _, _) in enumerate(stats) if fps >= WINDOW]:
        return {"name": name, "exact": False, "error": f"line {full[0]}: {stats[full[0]][0]} frames in a second, more "
                                                        f"than the {WINDOW}-frame window holds"}
    frames = sum(fps for fps, _, _ in stats[1:])
    if not frames:
        return {"name": name, "exact": False, "error": f"no frames in its {len(stats)} lines"}
    chosen, j = [len(stats) - 1], len(stats) - 1
    while j > 0:
        k, held = j - 1, stats[j][0]
        while k > 0 and held + stats[k][0] <= WINDOW:
            held += stats[k][0]
            k -= 1
        chosen.append(k)
        j = k
    windows = [stats[k] for k in chosen]
    return {"name": name, "exact": False, "frames": frames, "windows": len(windows),
            "over_p95": min(frames, sum(over(stat, P95) for _, stat, _ in windows)),
            "over_p99": min(frames, sum(over(stat, P99) for _, stat, _ in windows)),
            "dropped": round(min(frames, sum(math.floor((o + 0.5) / 100 * WINDOW) for _, _, o in windows)) / frames, 4),
            "max": max(stat[3] for _, stat, _ in windows)}


def passes(result):
    if "error" in result:
        return False
    if result["exact"]:
        return result["p95"] <= P95 and result["p99"] <= P99 and result["dropped"] < DROPPED
    return (result["over_p95"] <= allowed(result["frames"], 0.95) and result["over_p99"] <= allowed(result["frames"], 0.99)
            and result["dropped"] < DROPPED)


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
    return exact(name, work, [refresh(name, events, page)] * len(work))


def refresh(name, events, page):
    """The display's refresh interval (ms): the median gap between the compositor's `BeginFrame`s, one per vsync
    whether or not the page drew in it."""
    begins = sorted(e["ts"] for e in events if e.get("name") == "BeginFrame" and e.get("pid") == page)
    if len(begins) < 2:
        raise ValueError(f"{name}: no BeginFrame in the trace")
    gaps = sorted((b - a) / 1000 for a, b in zip(begins, begins[1:]))
    return gaps[len(gaps) // 2]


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


def listed(output):
    """What `adb devices` printed after its heading, as [serial, state], whatever the state."""
    lines = output.splitlines()
    if "List of devices attached" not in lines:
        raise RuntimeError(f"not a device list: {output!r}")
    return [line.split("\t") for line in lines[lines.index("List of devices attached") + 1:] if line.strip()]


def adb_for(serial):
    """adb on a running server of its own, which must list nothing but the emulator: `nsh test` takes the first device it lists."""
    for name in ("ADB_SERVER_SOCKET", "ANDROID_ADB_SERVER_ADDRESS"):
        if name in os.environ:
            raise RuntimeError(f"{name} would send adb to another server than port {ADB_PORT}: unset it")
    # adb starts a missing server by itself, and that one takes the USB phones other projects use.
    with socket.socket() as probe:
        if probe.connect_ex(("127.0.0.1", int(ADB_PORT))) != 0:
            raise RuntimeError(f"no adb server on port {ADB_PORT}: see docs/environment.md")
    env = {"ANDROID_ADB_SERVER_PORT": ADB_PORT}
    devices = listed(subprocess.run(["adb", "devices"], env={**os.environ, **env}, capture_output=True, text=True,
                                    check=True).stdout)
    if devices != [[serial, "device"]]:
        raise RuntimeError(f"adb on port {ADB_PORT} lists {devices}, not only {serial}")
    return ["adb", "-P", ADB_PORT, "-s", serial], env


def scenarios(path):
    """Scenario names in the test file at `path`, or in the test files under the directory (hidden ones skipped)."""
    path = source.ROOT / path
    files = [path] if path.is_file() else [f for f in sorted(path.rglob("*.test.ts*"))
                                           if not any(p.startswith(".") or p == "node_modules"
                                                      for p in f.relative_to(path).parts)]
    return [n for f in files for n in SCENARIO.findall(f.read_text(encoding="utf-8"))]


def measure(target, path, serial):
    """Runs the tests at `path` (a file or a directory) with `nsh test` on `target` and yields each scenario's result;
    a failed test, or one without a result when `nsh test` ends, is an error result, and so is the last one measured when
    `nsh test` exits non-zero without a failed test (it may have crashed as it ended)."""
    expected = scenarios(path)
    command = [source.nsh(), "-v", "test", path, "--filter", SCENARIO_TEST, "--target", target] + (["--fps"] if target in FPS_TARGETS else [])
    env = {**os.environ, **OPTIMIZED}
    if target == "android":
        adb, extra = adb_for(serial)
        env.update(extra)
    print("$", " ".join(command), file=sys.stderr, flush=True)
    proc = subprocess.Popen(command, cwd=source.ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                            text=True, encoding="utf-8", errors="replace")
    collector = Seconds() if target in FPS_TARGETS else Android(adb) if target == "android" else Web(proc.pid)
    log, seen, last, failed, started = [], set(), None, False, None

    def result(r):
        nonlocal last
        seen.add(r["name"])
        last = r
        return r

    for line in proc.stdout:
        log.append(line)
        if f := FAILED.search(line):
            failed = True
            print(f"!! {line.strip()}", file=sys.stderr, flush=True)
            for name in [n for n in expected if n.split()[:2] == f["name"].split()] or [f["name"]]:
                yield result({"name": name, "exact": True, "error": line.strip()})
            continue
        try:
            if m := MARK.search(line):
                if m["name"] == "-":
                    done = collector.stop()
                else:
                    done = collector.close()
                    collector.start(started := m["name"])
            else:
                done = collector.line(line)
        except ValueError as e:
            name = str(e).split(": ", 1)[0]
            print(f"!! {e}", file=sys.stderr, flush=True)
            done = {"name": name, "exact": True, "error": str(e).split(": ", 1)[1]}
        if done and done["name"] not in seen:
            yield result(done)
    code = proc.wait()
    if code == 0 and (done := collector.close()) and done["name"] not in seen:
        yield result(done)
    if code == 0:
        missing = [n for n in expected if n not in seen]
    else:
        sys.stderr.write("".join(log[-40:]))
        missing = [n for n in expected if n not in seen]
        if not failed and last and "error" not in last and last["name"] == started:
            missing.insert(0, last["name"])
        if not failed and not missing:
            missing = [str(path)]
    for name in missing:
        yield result({"name": name, "exact": True, "error": f"no result: nsh test exited with {code}"})


def describe(r):
    if "error" in r:
        return f"{r['name']}: {r['error']}"
    if r["exact"]:
        return f"{r['name']}: {r['frames']} 帧 p95 {r['p95']:.2f}ms p99 {r['p99']:.2f}ms 掉帧 {r['dropped']:.2%}"
    return (f"{r['name']}: 约 {r['frames']} 帧 {r['windows']} 个 {WINDOW} 帧窗口（上界） 超 {P95}ms ≤{r['over_p95']} 帧"
            f"（容许 {allowed(r['frames'], 0.95)}） 超 {P99:g}ms ≤{r['over_p99']} 帧（容许 {allowed(r['frames'], 0.99)}）"
            f" 掉帧 ≤{r['dropped']:.2%} max ≤{r['max']:.2f}ms")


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
    parser.add_argument("tests", nargs="*", help="scenario files, one `nsh test` each (default: all of perf/ in one run)")
    args = parser.parse_args()
    device = args.device or args.target
    path = RESULTS / f"{device}.json"
    RESULTS.mkdir(parents=True, exist_ok=True)
    results = []
    for test in args.tests or ["."]:
        for r in measure(args.target, test, args.serial):
            results.append(r)
            print(f"{'PASS' if passes(r) else 'FAIL'}  {describe(r)}", flush=True)
            path.write_text(json.dumps(merge(path, device, args.target, [r]), ensure_ascii=False, indent=2) + "\n",
                            encoding="utf-8", newline="\n")
    print(f"报告：{path.relative_to(source.ROOT).as_posix()}")
    sys.exit(0 if results and all(passes(r) for r in results) else 1)


if __name__ == "__main__":
    main()
