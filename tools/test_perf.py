import unittest

import perf

LINE = (" info nsh::perf fps {fps}/60 frame 0.50/0.40/{p95}/{max} gap 16.67/16.67/16.80/17.00 over {over}% "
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

    def test_fps_lines_with_frames_in_their_window_bound_the_scenario_and_the_line_after_its_end_counts(self):
        result, = seconds(LINE.format(fps=60, p95="1.20", max="2.00", over=0),
                          LINE.format(fps=0, p95="0.00", max="0.00", over=5),
                          LINE.format(fps=0, p95="2.40", max="3.50", over=1))
        self.assertEqual((result["frames"], result["p95"], result["p99"], result["dropped"]), (60, 2.4, 3.5, 0.01))
        self.assertFalse(result["exact"])
        self.assertFalse(perf.passes(result))

    def test_a_scenario_without_frames_is_an_error(self):
        with self.assertRaisesRegex(ValueError, "no frames"):
            seconds(LINE.format(fps=0, p95="0.00", max="0.00", over=0))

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

    def test_trace_frames_sum_the_page_main_thread_tasks(self):
        def frame(ph, ts, pid=7):
            return {"name": "AnimationFrame", "ph": ph, "ts": ts, "pid": pid, "tid": 1}

        def task(ts, dur, tid=1):
            return {"name": "ThreadControllerImpl::RunTask", "ph": "X", "ts": ts, "dur": dur, "pid": 7, "tid": tid}

        events = [{"name": "thread_name", "pid": 7, "tid": 1, "args": {"name": "CrRendererMain"}},
                  {"name": "thread_name", "pid": 7, "tid": 2, "args": {"name": "Compositor"}},
                  frame("b", 0), frame("e", 16_000), frame("b", 16_667), frame("e", 33_000), frame("b", 1, pid=9),
                  task(1_000, 2_000), task(15_000, 3_000), task(17_000, 20_000), task(17_000, 9_000, tid=2)]
        result = perf.trace_result("0001 Button", events)
        self.assertEqual((result["frames"], result["p95"], result["dropped"]), (2, 17.333, 0.5))

    def test_merge_replaces_scenarios_of_the_same_name(self):
        old = {"name": "0001 Button", "frames": 1, "exact": True, "p95": 9.0, "p99": 9.0, "dropped": 0.0}
        new = {**old, "p95": 1.0, "p99": 1.0}
        path = perf.RESULTS / "missing-device.json"
        report = perf.merge(path, "windows", "windows", [old])
        self.assertFalse(report["scenarios"][0]["pass"])
        self.assertEqual(perf.merge(path, "windows", "windows", [new])["scenarios"][0]["p95"], 1.0)


if __name__ == "__main__":
    unittest.main()
