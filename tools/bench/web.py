"""Scenarios in Chrome on an Android device: touches synthesized over CDP, frames read from Chrome's frame reporter."""

from __future__ import annotations

import base64
import functools
import http.server
import json
import threading
import time
import urllib.request
from collections.abc import Callable
from pathlib import Path

from cdp import Cdp

PORT = 8791
DEVTOOLS = 9222
FLAGS = "--disable-fre --no-default-browser-check --no-first-run"
FLAGS_FILE = "/data/local/tmp/chrome-command-line"
CATEGORIES = "benchmark,cc"
DROPPED = ("STATE_DROPPED", "STATE_PRESENTED_PARTIAL")
PRESENTED = "STATE_PRESENTED_ALL"
IDLE = "STATE_NO_UPDATE_DESIRED"
CENTER = ("(() => {{ const e = {find}; if (!e) return null; e.scrollIntoView({{ block: 'center', behavior: 'instant' }});"
          " const r = e.getBoundingClientRect(); return {{ x: r.x + r.width / 2, y: r.y + r.height / 2 }}; }})()")
STATE = ("(() => {{ const e = {find}; return e && (e.getAttribute('aria-valuenow') ?? e.getAttribute('aria-valuetext')"
         " ?? e.innerText); }})()")


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args) -> None:
        return


def find(selector: str) -> str:
    """The page expression of an nsh/test-style selector: `label:<accessibility label>` or `text:<text>`."""
    kind, _, value = selector.partition(":")
    if kind == "label":
        # A control and its caption text can share a label: the control is the one with a role.
        return (f"(document.querySelector({json.dumps(f'[role][aria-label={json.dumps(value)}]')})"
                f" ?? document.querySelector({json.dumps(f'[aria-label={json.dumps(value)}]')}))")
    if kind == "text":
        path = json.dumps(f"//*[text()={json.dumps(value)}]")
        return f"document.evaluate({path}, document, null, XPathResult.FIRST_ORDERED_NODE_TYPE).singleNodeValue"
    raise ValueError(f"unknown selector {selector!r}: use label:… or text:…")


def center(cdp: Cdp, selector: str, timeout: float = 10) -> dict:
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        if cdp.evaluate(CENTER.format(find=find(selector))):
            time.sleep(0.3)
            return cdp.evaluate(CENTER.format(find=find(selector)))
        time.sleep(0.2)
    raise RuntimeError(f"nothing matches {selector} on the page")


def gone(cdp: Cdp, selector: str, timeout: float = 5) -> None:
    until = time.monotonic() + timeout
    while time.monotonic() < until:
        if not cdp.evaluate(f"!!{find(selector)}"):
            return
        time.sleep(0.1)
    raise RuntimeError(f"{selector} stays on the page")


def swipe(cdp: Cdp, at: dict, dy: float, speed: int, fling: bool) -> None:
    cdp.call("Input.synthesizeScrollGesture", x=at["x"], y=at["y"], xDistance=0, yDistance=dy, speed=speed,
             preventFling=not fling, gestureSourceType="touch")


def run(cdp: Cdp, actions: list[dict]) -> None:
    """Performs a scenario's `web` actions; a swipe that changes nothing on its element is an error."""
    for action in actions:
        if "repeat" in action:
            for _ in range(action["repeat"]):
                run(cdp, action["do"])
        elif "swipe" in action:
            target = action["swipe"]
            before = cdp.evaluate(STATE.format(find=find(target)))
            swipe(cdp, center(cdp, target), action["dy"], action.get("speed", 1200), action.get("fling", False))
            time.sleep(0.1)
            if cdp.evaluate(STATE.format(find=find(target))) == before:
                raise RuntimeError(f"a swipe on {target} changed nothing: {before!r}")
        elif "tap" in action:
            at = center(cdp, action["tap"])
            cdp.call("Input.synthesizeTapGesture", x=at["x"], y=at["y"], gestureSourceType="touch")
        elif "dismiss" in action:
            swipe(cdp, center(cdp, action["dismiss"], timeout=5), 400, 2000, True)
            gone(cdp, action["dismiss"])
        elif "find" in action:
            center(cdp, action["find"])
        elif "wait" in action:
            time.sleep(action["wait"] / 1000)
        else:
            raise ValueError(f"unknown web action {action}")


def first_selector(actions: list[dict]) -> str | None:
    for action in actions:
        if "repeat" in action and (selector := first_selector(action["do"])):
            return selector
        for key in ("swipe", "tap", "dismiss", "find"):
            if key in action:
                return action[key]
    return None


def page_socket() -> str:
    with urllib.request.urlopen(f"http://127.0.0.1:{DEVTOOLS}/json/list", timeout=10) as reply:
        pages = json.load(reply)
    for page in pages:
        if page.get("type") == "page" and page.get("url", "").startswith(f"http://localhost:{PORT}"):
            return page["webSocketDebuggerUrl"]
    raise RuntimeError(f"no Chrome tab on http://localhost:{PORT}: {[p.get('url') for p in pages]}")


def traced(cdp: Cdp, actions: list[dict]) -> list[dict]:
    """Chrome's trace events while `actions` run."""
    cdp.call("Tracing.start", categories=CATEGORIES, transferMode="ReturnAsStream")
    run(cdp, actions)
    cdp.last += 1
    cdp.send(json.dumps({"id": cdp.last, "method": "Tracing.end", "params": {}}))
    handle = None
    while handle is None:
        message = json.loads(cdp.receive())
        if message.get("method") == "Tracing.tracingComplete":
            handle = message["params"]["stream"]
    chunks = []
    while True:
        part = cdp.call("IO.read", handle=handle, size=1 << 20)
        data = part.get("data", "")
        chunks.append(base64.b64decode(data).decode() if part.get("base64Encoded") else data)
        if part.get("eof"):
            break
    cdp.call("IO.close", handle=handle)
    events = json.loads("".join(chunks))
    return events["traceEvents"] if isinstance(events, dict) else events


def dropped(reports: list[dict]) -> bool:
    """Chrome dropped a frame that affects smoothness, or a main-thread update never reached the screen."""
    if any(r.get("affects_smoothness") and r.get("state") in DROPPED for r in reports):
        return True
    main = any(r.get("has_main_animation") or r.get("has_smooth_input_main") for r in reports)
    return main and not any(r.get("state") == PRESENTED for r in reports)


def readings(events: list[dict], hz: int) -> dict:
    """A frame per frame sequence that wanted an update, through the last one whose main-thread part was shown."""
    frames: dict[int, list[dict]] = {}
    for event in events:
        report = event.get("args", {}).get("chrome_frame_reporter") if event.get("name") == "PipelineReporter" else None
        if report and report.get("state") != IDLE:
            frames.setdefault(report["frame_sequence"], []).append(report)
    shown = [sequence for sequence, reports in frames.items() if any(r.get("state") == PRESENTED for r in reports)]
    # Later sequences were still in flight when the trace ended.
    judged = [reports for sequence, reports in frames.items() if shown and sequence <= max(shown)]
    if len(judged) < 60:
        raise RuntimeError(f"only {len(judged)} frames in Chrome's trace")
    share = 100 * sum(dropped(reports) for reports in judged) / len(judged)
    return {
        "source": "Chrome PipelineReporter",
        "frames": len(judged),
        "hz": hz,
        "drop_pct": round(share, 2),
        "verdict": "pass" if share < 1.0 else "fail",
    }


def measure(site: Path, scenarios: list[dict], adb: Callable[..., str], hz: Callable[[], int],
            log: Callable[[str], None]) -> list[dict]:
    if not (site / "index.html").is_file():
        raise SystemExit(f"no web package at {site}")
    for scenario in scenarios:
        if not scenario.get("web") or not first_selector(scenario["web"]):
            raise SystemExit(f"{scenario['name']} has no web actions on an element")
    handler = functools.partial(Quiet, directory=str(site))
    server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    adb("reverse", f"tcp:{PORT}", f"tcp:{PORT}")
    adb("forward", f"tcp:{DEVTOOLS}", "localabstract:chrome_devtools_remote")
    # Chrome reads its flags file as the debug app: no first-run screens in the way.
    adb("shell", "am", "set-debug-app", "--persistent", "com.android.chrome")
    adb("shell", f"echo '_ {FLAGS}' > {FLAGS_FILE}")
    try:
        adb("shell", "am", "force-stop", "com.android.chrome")
        adb("shell", "am", "start", "-a", "android.intent.action.VIEW", "-d", f"http://localhost:{PORT}/",
            "com.android.chrome")
        time.sleep(5)
        cdp = Cdp(page_socket())
        results = []
        for scenario in scenarios:
            log(f"{scenario['name']} in Chrome")
            cdp.call("Page.reload", ignoreCache=True)
            center(cdp, first_selector(scenario["web"]), timeout=30)
            time.sleep(1.5)
            events = traced(cdp, scenario["web"])
            results.append({"name": scenario["name"], "component": scenario["component"], "site": str(site),
                            **readings(events, hz())})
        return results
    finally:
        server.shutdown()
        adb("shell", "am", "clear-debug-app")
        adb("shell", "rm", "-f", FLAGS_FILE)
        adb("reverse", "--remove", f"tcp:{PORT}")
        adb("forward", "--remove", f"tcp:{DEVTOOLS}")
