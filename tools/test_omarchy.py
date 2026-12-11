import unittest

import omarchy
from test_perf import LINE


def fps(p95="0.90", max="1.00", over=0):
    return LINE.format(fps=60, p95=p95, max=max, over=over, gap="16.67")


def run(themes, shown, modes, slow=None, passed=True):
    lines = [f" info ely::theme omarchy {t} {m}\n" for t, m in zip(themes, modes)]
    for i, at in enumerate(shown, 1):
        late = ("9.00", "12.00", 2) if slow == i else ()
        lines += [f"@@perf omarchy switch {i}\n", fps(), fps(), f"switch {i} at {at}: title red\n", fps(*late),
                  "@@perf -\n", fps(*late)]
    if passed:
        lines.append("✓ follow.test.ts › omarchy: the app follows each theme set and keeps its state\n")
    return lines


DARK_LIGHT = ["dark", "light", "dark", "light", "dark"]
THEMES = ["catppuccin", "catppuccin-latte", "gruvbox", "flexoki-light", "nord"]


class OmarchyTest(unittest.TestCase):
    def test_five_switches_light_and_dark_within_the_limit_pass(self):
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000],
                                run(THEMES, [1100, 2400, 3050, 4499, 5200], DARK_LIGHT), 0)
        self.assertEqual([s["ms"] for s in record["switches"]], [100, 400, 50, 499, 200])
        self.assertEqual([s["mode"] for s in record["switches"]], DARK_LIGHT)
        self.assertTrue(all(s["frames"]["pass"] for s in record["switches"]))
        self.assertEqual(omarchy.failures(record), [])

    def test_a_slow_update_slow_frames_a_lost_state_or_a_theme_error_fails(self):
        lines = run(THEMES, [1100, 2600, 3050, 4100, 5100], DARK_LIGHT, slow=3, passed=False)
        lines.append(" error ely::theme omarchy osaka-jade: no colors.toml; falls back to orthographic\n")
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000], lines, 1)
        found = omarchy.failures(record)
        self.assertIn("catppuccin-latte: 600 ms", found)
        self.assertTrue(any(f.startswith("gruvbox: omarchy switch 3") for f in found), found)
        self.assertIn("测试未通过：状态未保持或未跟随", found)
        self.assertTrue(any("falls back" in f for f in found), found)

    def test_fewer_than_five_switches_or_one_mode_fails(self):
        record = omarchy.report(THEMES[:4:2], [1000, 2000], run(THEMES[:4:2], [1100, 2100], ["dark", "dark"]), 0)
        self.assertEqual(omarchy.failures(record), ["2 次切换，明暗 ['dark']"])

    def test_a_switch_the_test_never_saw_has_no_time(self):
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000],
                                run(THEMES, [1100, 2100, 3100, 4100], DARK_LIGHT), 0)
        self.assertIsNone(record["switches"][4]["ms"])
        self.assertIn("nord: None ms", omarchy.failures(record))


if __name__ == "__main__":
    unittest.main()
