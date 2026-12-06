import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).parent))

import bench  # noqa: E402
import web  # noqa: E402
from verdict import judge  # noqa: E402


def row(start: int, flags: int = 0) -> dict:
    return {"IntendedVsync": start, "SyncQueued": start + 3_000_000, "HandleInputStart": start + 1_000_000,
            "Flags": flags, "FrameInterval": 8_333_333}


class DemoTest(unittest.TestCase):
    def test_fixture_imports_the_gallery_demo_from_its_directory(self):
        at = bench.ROOT / "apps" / "gallery" / ".nsh" / "bench"
        source = bench.demo_source("Knob", at)
        self.assertIn('import Demo from "../../demos/Knob";', source)
        self.assertIn("mount(Fixture);", source)

    def test_missing_demo_is_an_error(self):
        with self.assertRaises(SystemExit):
            bench.demo_source("NoSuchComponent", bench.ROOT)

    def test_scenario_takes_exactly_one_of_demo_and_entry(self):
        (bench.ROOT / ".tmp").mkdir(exist_ok=True)
        with tempfile.TemporaryDirectory(dir=bench.ROOT / ".tmp") as work:
            for scenario in ({"name": "x"}, {"name": "x", "demo": "Knob", "entry": "App.tsx"}):
                with self.assertRaises(SystemExit):
                    bench.entry_of(scenario, bench.ROOT, Path(work))
            self.assertEqual(bench.entry_of({"name": "Knob drag", "demo": "Knob"}, bench.ROOT, Path(work)),
                             "./knob-drag.tsx")
            self.assertTrue((Path(work) / "knob-drag.tsx").is_file())

    def test_web_app_of_a_demo_points_at_the_crate_and_host(self):
        app = bench.demo_app("Fader", "test-fader")
        try:
            manifest = (app / "nsh.json").read_text(encoding="utf-8")
            self.assertIn('"rust": "../../../../crates/ely-nsh"', manifest)
            self.assertIn('"host": "host.js"', manifest)
            self.assertTrue((app / "host.js").is_file())
        finally:
            for file in app.iterdir():
                file.unlink()
            app.rmdir()


FULL = {"the fixture reports full motion": True}
FIXTURES = Path(__file__).parent / "fixtures"


class VerdictTest(unittest.TestCase):
    def test_pass_needs_every_fact_and_every_upper_bound(self):
        self.assertEqual(judge([(0.0, 0.5)], {"a": True})["verdict"], "pass")
        self.assertEqual(judge([(0.0, 1.5)], {"a": True})["verdict"], "undecided")
        self.assertEqual(judge([(0.0, 0.5)], {"a": False}), {"verdict": "undecided", "facts_missing": ["a"]})
        self.assertEqual(judge([(1.0, 1.0), (0.0, 0.0)], {"a": False})["verdict"], "fail")


class AndroidTest(unittest.TestCase):
    def readings(self, summary: str, rows: list[dict]) -> bench.AndroidReadings:
        readings = bench.AndroidReadings()
        readings.package = "p"
        readings.summary = summary
        readings.rows = {(r["IntendedVsync"], r["SyncQueued"]): r for r in rows}
        return readings

    def test_poller_failure_surfaces_at_the_end_mark(self):
        readings = bench.AndroidReadings()
        with mock.patch.object(bench, "adb", return_value="topResumedActivity=a b com.x/.Main"), \
                mock.patch.object(readings, "collect", side_effect=RuntimeError("adb gone")):
            readings.mark("start")
            readings.poller.join()
            with self.assertRaisesRegex(RuntimeError, "adb gone"):
                readings.mark("end")

    def test_summary_and_rows_come_from_one_snapshot(self):
        dump = ("Total frames rendered: 1\nJanky frames: 0 (0.00%)\n---PROFILEDATA---\n"
                "Flags,IntendedVsync,HandleInputStart,SyncQueued,FrameInterval,\n0,1,2,3,4,\n---PROFILEDATA---\n")
        readings = bench.AndroidReadings()
        readings.poller = None
        with mock.patch.object(bench, "adb", return_value=dump):
            readings.mark("end")
        self.assertEqual(readings.summary, dump)
        self.assertEqual(len(readings.rows), 1)

    def test_janky_share_comes_from_raw_counts(self):
        rows = [row(i * 8_333_333) for i in range(20000)]
        result = self.readings("Total frames rendered: 20000\nJanky frames: 199 (1.00%)", rows).result(FULL)
        self.assertEqual(result["janky"], 199)
        self.assertEqual(result["verdict"], "pass")
        self.assertEqual(result["moving_fps"], 120.0)

    def test_frames_without_timings_widen_the_upper_bound_only(self):
        rows = [row(i * 8_333_333) for i in range(198)] + [row(i * 8_333_333, flags=1) for i in range(198, 200)]
        result = self.readings("Total frames rendered: 200\nJanky frames: 0 (0.00%)", rows).result(FULL)
        self.assertEqual(result["unobserved"], 2)
        self.assertEqual(result["over_budget_pct"], [0.0, 1.0])
        self.assertEqual(result["verdict"], "undecided")

    def test_slow_timed_frames_fail(self):
        rows = [row(i * 8_333_333) for i in range(200)]
        for r in rows[:2]:
            r["SyncQueued"] = r["HandleInputStart"] + 9_000_000
        result = self.readings("Total frames rendered: 200\nJanky frames: 0 (0.00%)", rows).result(FULL)
        self.assertEqual(result["verdict"], "fail")

    def test_each_missing_fact_keeps_a_clean_run_from_passing(self):
        clean = ([row(i * 8_333_333) for i in range(200)], 200, 0, {**FULL})
        cases = {
            "reduced motion": (clean[0], 200, 0, {"the fixture reports full motion": False}),
            "more rows than frames": (clean[0], 150, 0, FULL),
            "too few frames": (clean[0][:40], 40, 0, FULL),
            "frames never sampled": (clean[0][:190], 200, 0, FULL),
            "no timed frames": ([row(i, flags=1) for i in range(200)], 200, 0, FULL),
        }
        self.assertEqual(bench.android_reading(*clean)["verdict"], "pass")
        for name, case in cases.items():
            with self.subTest(name):
                self.assertNotEqual(bench.android_reading(*case)["verdict"], "pass")

    def test_recorded_oscilloscope_run_replays_as_undecided(self):
        recorded = json.loads((FIXTURES / "oscilloscope-android-60hz.json").read_text(encoding="utf-8"))
        rows = [dict(zip(recorded["keys"], values)) for values in recorded["rows"]]
        result = bench.android_reading(rows, recorded["rendered"], recorded["janky"], FULL)
        # Seven of 537 frames have no row: unobserved, not over budget and not an error.
        self.assertEqual(result["unobserved"], 7)
        self.assertEqual(result["over_budget_pct"][0], 0.0)
        self.assertEqual(result["verdict"], "undecided")

    def test_dump_without_framestats_is_an_error(self):
        readings = bench.AndroidReadings()
        with mock.patch.object(bench, "adb", return_value="Profile data in ms: (garbled)"):
            with self.assertRaisesRegex(RuntimeError, "no framestats"):
                readings.collect()

    def test_unreadable_summary_is_an_error(self):
        with self.assertRaises(RuntimeError):
            self.readings("nothing", [row(0)]).result(FULL)


class ReportTest(unittest.TestCase):
    def test_native_cells_give_fps_and_bound_drops(self):
        s = {"source": "nsh --fps", "hz": 60, "moving_fps": 59.9, "frames": [700, 760],
             "worst_window_p95_ms": 3.1, "max_ms": 7.0, "over_budget_pct": [0.0, 0.4], "windows_cover": True}
        cells = bench.cells(s)
        self.assertEqual(cells[1], "59.9")
        self.assertEqual(cells[-1], "not observed")

    def test_records_without_fps_show_a_dash(self):
        s = {"source": "Chrome PipelineReporter", "hz": 120, "frames": 2723, "drop_pct": 0.07}
        self.assertEqual(bench.cells(s)[1], "—")


class FakeCdp:
    def __init__(self, values: list[object]) -> None:
        self.values = values
        self.calls: list[str] = []

    def evaluate(self, expression: str) -> object:
        return self.values.pop(0) if len(self.values) > 1 else self.values[0]

    def call(self, method: str, **params) -> dict:
        self.calls.append(method)
        return {}


class WebTest(unittest.TestCase):
    def test_tap_that_changes_nothing_is_an_error(self):
        cdp = FakeCdp(["same"])
        with mock.patch.object(web.time, "sleep"), mock.patch.object(web, "center", return_value={"x": 1, "y": 1}):
            with self.assertRaisesRegex(RuntimeError, "changed nothing"):
                web.run(cdp, [{"tap": "text:GO"}])

    def test_tap_waits_for_its_expected_element(self):
        cdp = FakeCdp([False, False, True])
        with mock.patch.object(web.time, "sleep"), mock.patch.object(web, "center", return_value={"x": 1, "y": 1}):
            web.run(cdp, [{"tap": "text:GO", "expect": "text:Done"}])
        self.assertEqual(cdp.calls, ["Input.synthesizeTapGesture"])

    def test_an_expected_element_already_shown_is_an_error(self):
        cdp = FakeCdp([True, False])
        with mock.patch.object(web.time, "sleep"), mock.patch.object(web, "center", return_value={"x": 1, "y": 1}):
            with self.assertRaisesRegex(RuntimeError, "before the tap"):
                web.run(cdp, [{"tap": "text:GO", "expect": "text:Done"}])

    def test_element_state_covers_scroll_offsets(self):
        self.assertIn("scrollTop", web.STATE)

    def test_every_target_rejects_a_scenario_without_exactly_one_entry(self):
        for scenario in ({"name": "x"}, {"name": "x", "demo": "Knob", "entry": "App.tsx"}):
            with self.assertRaises(SystemExit):
                bench.validate(scenario)

    def test_swipe_reads_its_value_after_scrolling_into_view(self):
        order: list[str] = []
        cdp = FakeCdp(["40", "50"])
        cdp.evaluate = lambda expression: order.append("read") or ("40" if order.count("read") == 1 else "50")
        with mock.patch.object(web, "center", side_effect=lambda *_: order.append("center") or {"x": 1, "y": 1}):
            web.run(cdp, [{"swipe": "label:GAIN", "dy": 120}])
        self.assertEqual(order[:2], ["center", "read"])

    def test_moving_fps_from_presented_frames(self):
        self.assertEqual(web.readings(frames(80), 120, {})["moving_fps"], 120.0)

    def test_web_verdict_bounds_unknown_and_in_flight_frames(self):
        motion = {"the page reports full motion": True}
        self.assertEqual(web.readings(frames(200), 120, motion)["verdict"], "pass")
        odd = frames(200)
        odd[5]["args"]["chrome_frame_reporter"]["state"] = "STATE_SOMETHING_NEW"
        self.assertEqual(web.readings(odd, 120, motion)["drop_pct"], [0.0, 0.5])
        stalled = frames(200) + [frame(200 + i, "STATE_DROPPED") for i in range(5)]
        stalled[-1]["args"]["chrome_frame_reporter"]["affects_smoothness"] = False
        result = web.readings(stalled, 120, motion)
        self.assertEqual(result["unobserved"], 5)
        self.assertEqual(result["verdict"], "undecided")
        self.assertEqual(web.readings(frames(40), 120, motion)["verdict"], "undecided")
        self.assertEqual(web.readings(frames(200), 120, {"the page reports full motion": False})["verdict"],
                         "undecided")


def frame(sequence: int, state: str = "STATE_PRESENTED_ALL") -> dict:
    return {"name": "PipelineReporter", "ts": sequence * 8333.3,
            "args": {"chrome_frame_reporter": {"frame_sequence": sequence, "state": state}}}


def frames(count: int) -> list[dict]:
    return [frame(i) for i in range(count)]


if __name__ == "__main__":
    unittest.main()
