import re
import unittest
from unittest import mock

import perf

LINE = (" info nsh::fps fps {fps}/60 frame 0.50/0.40/{p95}/{max} gap {gap}/16.67/16.80/17.00 over {over}% "
        "tick 0.02/0.02/0.04/0.05 commits 3 js 0.1/0.1/0.1/0.1 core 0.1/0.1/0.1/0.1 items 4 engine 1% cpu 5% mem 90.0 MB")
HEADER = ("Flags,FrameTimelineVsyncId,IntendedVsync,Vsync,InputEventId,HandleInputStart,AnimationStart,"
          "PerformTraversalsStart,DrawStart,FrameDeadline,FrameInterval,FrameStartTime,SyncQueued,SyncStart,"
          "IssueDrawCommandsStart,SwapBuffers,FrameCompleted,DequeueBufferDuration,QueueBufferDuration,GpuCompleted,"
          "SwapBuffersCompleted,DisplayPresentTime,CommandSubmissionCompleted,")
MS = 1_000_000


def row(flags, vsync, ui, render, completed=True):
    values = [flags, 1, vsync, vsync, 0, vsync] + [0] * 3 + [vsync + 16_666_666, 0, 0, vsync + ui * MS, vsync + ui * MS,
                                                          0, vsync + (ui + render + 1) * MS] + [0] * 7
    values[16] = vsync + (ui + render + 2) * MS if completed else 0
    values[17] = MS
    return ",".join(map(str, values)) + ","


def seconds(*lines):
    collector = perf.Seconds()
    collector.start("0001 Button")
    done = [collector.line(line) for line in lines[:-1]]
    collector.stop()
    return [d for d in done if d] + [collector.line(lines[-1])]


class PerfTest(unittest.TestCase):
    def test_nearest_rank_as_nsh_takes_it(self):
        values = list(range(1, 101))
        self.assertEqual(perf.nearest(values, 0.95), 95)
        self.assertEqual(perf.nearest(values, 0.99), 99)
        self.assertEqual(perf.nearest([3.0], 0.99), 3.0)

    def test_every_frame_over_a_limit_counts_against_the_scenario(self):
        def line(p95, max, over=0, fps=60):
            return LINE.format(fps=fps, p95=p95, max=max, over=over, gap="16.67")

        slow_start = seconds(line("1.00", "20.00"), line("1.00", "20.00"), line("1.00", "1.00"), line("1.00", "1.00"),
                             line("1.00", "1.00"), line("1.00", "1.00"))[0]
        self.assertEqual((slow_start["frames"], slow_start["windows"], slow_start["over_p99"]), (300, 4, 12))
        self.assertFalse(slow_start["exact"])
        self.assertFalse(perf.passes(slow_start))
        steady = seconds(*[line("1.20", "6.00")] * 6)[0]
        self.assertEqual((steady["over_p95"], steady["over_p99"], steady["dropped"]), (0, 0, 0.0))
        self.assertTrue(perf.passes(steady))
        busy = seconds(*[line("9.00", "9.50")] * 6)[0]
        self.assertEqual((busy["over_p95"], busy["over_p99"]), (300, 0))
        self.assertFalse(perf.passes(busy))
        late = seconds(*[line("1.00", "2.00", over=1)] * 6)[0]
        self.assertEqual(late["dropped"], round(4 / 300, 4))
        self.assertFalse(perf.passes(late))

    def test_counts_over_a_limit_are_at_most_the_scenario_frames(self):
        result = seconds(LINE.format(fps=60, p95="20.00", max="30.00", over=40, gap="16.67"),
                         LINE.format(fps=2, p95="20.00", max="30.00", over=40, gap="16.67"))[0]
        self.assertEqual((result["frames"], result["over_p95"], result["over_p99"], result["dropped"]), (2, 2, 2, 1.0))

    def test_chosen_windows_cover_every_frame(self):
        result = seconds(*[LINE.format(fps=fps, p95="1.00", max="2.00", over=0, gap="16.67")
                           for fps in (60, 60, 60, 60, 60, 60)])[0]
        self.assertEqual(result["windows"], 4)
        sparse = seconds(*[LINE.format(fps=20, p95="1.00", max="2.00", over=0, gap="50.00")] * 7)[0]
        self.assertEqual((sparse["frames"], sparse["windows"]), (120, 2))

    def test_a_second_of_more_frames_than_the_window_holds_is_an_error(self):
        result = seconds(*[LINE.format(fps=120, p95="1.00", max="2.00", over=0, gap="8.33")] * 3)[0]
        self.assertIn("120 frames in a second", result["error"])
        self.assertFalse(perf.passes(result))

    def test_a_scenario_without_frames_is_an_error(self):
        result = seconds(*[LINE.format(fps=0, p95="1.00", max="2.00", over=0, gap="16.67")] * 3)[0]
        self.assertIn("no frames", result["error"])

    def test_framestats_keep_normal_frames(self):
        text = "\n".join(["---PROFILEDATA---", HEADER, row(1, 1000 * MS, 30, 9), row(0, 2000 * MS, 1, 3),
                          row(0, 3000 * MS, 10, 9), "---PROFILEDATA---"])
        rows = perf.framestats(text)
        self.assertEqual([r["IntendedVsync"] for r in rows], [2000 * MS, 3000 * MS])
        result = perf.android_result("0001 Button", rows)
        self.assertEqual((result["frames"], result["p99"], result["dropped"]), (2, 19.0, 0.5))
        self.assertTrue(result["exact"])

    def test_an_incomplete_android_frame_is_an_error(self):
        rows = perf.framestats("\n".join([HEADER, row(0, 1000 * MS, 1, 1, completed=False)]))
        with self.assertRaisesRegex(ValueError, "not completed"):
            perf.android_result("0001 Button", rows)

    def test_trace_frames_sum_the_page_main_thread_tasks_against_the_vsync_interval(self):
        def frame(ph, ts, pid=7):
            return {"name": "AnimationFrame", "ph": ph, "ts": ts, "pid": pid, "tid": 1}

        def task(ts, dur, tid=1):
            return {"name": "ThreadControllerImpl::RunTask", "ph": "X", "ts": ts, "dur": dur, "pid": 7, "tid": tid}

        def vsync(ts):
            return {"name": "BeginFrame", "ph": "I", "ts": ts, "pid": 7, "tid": 3}

        events = [{"name": "thread_name", "pid": 7, "tid": 1, "args": {"name": "CrRendererMain"}},
                  {"name": "thread_name", "pid": 7, "tid": 2, "args": {"name": "Compositor"}},
                  frame("b", 0), frame("e", 16_000), frame("b", 33_333), frame("e", 52_000), frame("b", 1, pid=9),
                  task(1_000, 2_000), task(15_000, 3_000), task(34_000, 20_000), task(34_000, 9_000, tid=2),
                  vsync(0), vsync(16_667), vsync(33_333), vsync(50_000)]
        result = perf.trace_result("0001 Button", events)
        self.assertEqual((result["frames"], result["p95"], result["dropped"]), (2, 18.0, 0.5))

    def test_a_trace_without_vsyncs_is_an_error(self):
        events = [{"name": "AnimationFrame", "ph": "b", "ts": 0, "pid": 7, "tid": 1},
                  {"name": "AnimationFrame", "ph": "e", "ts": 5, "pid": 7, "tid": 1}]
        with self.assertRaisesRegex(ValueError, "no BeginFrame"):
            perf.trace_result("0001 Button", events)

    def test_adb_must_list_the_emulator_alone_in_any_state(self):
        head, emulator = "List of devices attached\n", "emulator-5554\tdevice\n"

        def adb(output, environ):
            with mock.patch.object(perf.socket, "socket") as probe, \
                    mock.patch.dict(perf.os.environ, environ, clear=True), \
                    mock.patch.object(perf.subprocess, "run", return_value=mock.Mock(stdout=output)):
                probe.return_value.__enter__.return_value.connect_ex.return_value = 0
                return perf.adb_for("emulator-5554")

        self.assertEqual(adb(head + emulator + "\n", {})[0], ["adb", "-P", perf.ADB_PORT, "-s", "emulator-5554"])
        for output in ("", head, head + "emulator-5554\toffline\n", head + emulator + "R58M\tunauthorized\n",
                       head + emulator + "emulator-5556\toffline\n", head + "R58M\tdevice\n"):
            with self.assertRaises(RuntimeError, msg=output):
                adb(output, {})
        for name in ("ADB_SERVER_SOCKET", "ANDROID_ADB_SERVER_ADDRESS"):
            with self.assertRaisesRegex(RuntimeError, name):
                adb(head + emulator, {name: "tcp:5037"})

    def test_a_failed_test_names_its_component(self):
        line = "✗ perf\\two_step_verify.test.ts › 1955 TwoStepVerify: mounts and switches themes (1m 3s)"
        self.assertEqual(perf.FAILED.search(line)["name"], "1955 TwoStepVerify")

    def test_merge_replaces_scenarios_of_the_same_name(self):
        old = {"name": "0001 Button", "frames": 1, "exact": True, "p95": 9.0, "p99": 9.0, "dropped": 0.0}
        new = {**old, "p95": 1.0, "p99": 1.0}
        path = perf.RESULTS / "missing-device.json"
        report = perf.merge(path, "windows", "windows", [old])
        self.assertFalse(report["scenarios"][0]["pass"])
        self.assertEqual(perf.merge(path, "windows", "windows", [new])["scenarios"][0]["p95"], 1.0)


    def run_measure(self, lines, code, expected):
        proc = mock.Mock(stdout=iter(lines), returncode=code)
        proc.wait.return_value = code
        with mock.patch.object(perf, "scenarios", return_value=expected), \
                mock.patch.object(perf.source, "nsh", return_value="nsh"), \
                mock.patch.object(perf.subprocess, "Popen", return_value=proc), mock.patch("sys.stderr"):
            return list(perf.measure("windows", ".", None))

    def test_a_failed_test_is_its_scenario_error(self):
        results = self.run_measure(["✗ perf\\button.test.ts › 0001 Button: mounts and switches themes (2s)\n"], 1,
                                   ["0001 Button press and theme"])
        self.assertEqual([r["name"] for r in results], ["0001 Button press and theme"])
        self.assertIn("✗", results[0]["error"])

    def test_scenarios_without_a_result_when_nsh_test_ends_are_errors(self):
        on = LINE.format(fps=60, p95="1.00", max="2.00", over=0, gap="16.67")
        lines = [" info js @@perf 0001 Button mount and theme\n"] + [on] * 4 + [" info js @@perf -\n", on,
                 " info js @@perf 0002 Toggle mount and theme\n"] + [on] * 4
        results = self.run_measure(lines, 1, ["0001 Button mount and theme", "0002 Toggle mount and theme",
                                              "0003 Icon mount and theme"])
        self.assertEqual([(r["name"], "error" in r) for r in results], [("0001 Button mount and theme", False),
                         ("0002 Toggle mount and theme", True), ("0003 Icon mount and theme", True)])
        self.assertEqual(results[1]["error"], "no result: nsh test exited with 1")

    def test_a_scenario_measured_before_nsh_test_fails_without_a_failed_test_is_an_error(self):
        on = LINE.format(fps=60, p95="1.00", max="2.00", over=0, gap="16.67")
        lines = [" info js @@perf 0001 Button mount and theme\n"] + [on] * 4 + [" info js @@perf -\n", on]
        results = self.run_measure(lines, 101, ["0001 Button mount and theme"])
        self.assertEqual([(r["name"], "error" in r) for r in results], [("0001 Button mount and theme", False),
                                                                          ("0001 Button mount and theme", True)])
        self.assertFalse(perf.passes(results[-1]))

    def test_a_failing_run_without_scenarios_is_an_error(self):
        results = self.run_measure(["boom\n"], 1, [])
        self.assertEqual([("error" in r) for r in results], [True])

    def test_scenario_names_come_from_the_test_files(self):
        names = perf.scenarios("perf/button.test.ts")
        self.assertEqual(names, ["0001 Button press and theme"])

    def test_the_filter_selects_the_scenarios_and_no_other_test(self):
        def names(files):
            return [n for f in files for n in re.findall(r'^test\("([^"]+)"', f.read_text(encoding="utf-8"), re.M)]

        scenarios = names((perf.source.ROOT / "perf").glob("*.test.ts"))
        others = names(perf.source.ROOT.glob("*.test.tsx"))
        self.assertTrue(scenarios and others)
        self.assertEqual([n for n in scenarios if perf.SCENARIO_TEST not in n], [])
        self.assertEqual([n for n in others if perf.SCENARIO_TEST in n], [])


if __name__ == "__main__":
    unittest.main()
