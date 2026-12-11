import unittest

import omarchy
from test_perf import LINE


def fps(p95="0.90", max="1.00", over=0):
    return LINE.format(fps=60, p95=p95, max=max, over=over, gap="16.67")


INK = {"dark": ("cdd6f4", "1e1e2e"), "light": ("4c4f69", "eff1f5")}


def run(shown, modes, slow=None, passed=True, schemes=None, page=None):
    lines = ["appearance dark\n"]
    for i, (at, m) in enumerate(zip(shown, modes), 1):
        late = ("9.00", "12.00", 2) if slow == i else ()
        ink, background = INK[m]
        lines += [f"@@perf omarchy switch {i}\n", fps(), fps(), f"appearance {(schemes or modes)[i - 1]}\n",
                  f"switch {i} at {at}: title #{ink}ff on #{page or background}ff\n", fps(*late), "@@perf -\n",
                  fps(*late)]
    if passed:
        lines.append("✓ follow.test.ts › omarchy: the app follows each theme set and keeps its state\n")
    return lines


DARK_LIGHT = ["dark", "light", "dark", "light", "dark"]
THEMES = ["catppuccin", "catppuccin-latte", "gruvbox", "flexoki-light", "nord"]


class OmarchyTest(unittest.TestCase):
    def test_five_switches_light_and_dark_within_the_limit_pass(self):
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000], DARK_LIGHT,
                                run([1100, 2400, 3050, 4499, 5200], DARK_LIGHT), 0)
        self.assertEqual([s["ms"] for s in record["switches"]], [100, 400, 50, 499, 200])
        self.assertEqual([s["shown"] for s in record["switches"]], DARK_LIGHT)
        self.assertTrue(all(s["frames"]["pass"] for s in record["switches"]))
        self.assertEqual(omarchy.failures(record), [])

    def test_a_slow_update_slow_frames_a_lost_state_or_a_theme_error_fails(self):
        lines = run([1100, 2600, 3050, 4100, 5100], ["dark", "light", "dark", "dark", "dark"], slow=3, passed=False)
        lines.append(" error ely::theme omarchy osaka-jade: no colors.toml; falls back to orthographic\n")
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000], DARK_LIGHT, lines, 1)
        found = omarchy.failures(record)
        self.assertIn("catppuccin-latte: 600 ms", found)
        self.assertIn("flexoki-light: light，应用显示 dark", found)
        self.assertTrue(any(f.startswith("gruvbox: omarchy switch 3") for f in found), found)
        self.assertIn("测试未通过：状态未保持或未跟随", found)
        self.assertTrue(any("falls back" in f for f in found), found)

    def test_the_app_scheme_not_the_ink_decides_and_low_contrast_fails(self):
        lines = run([1100, 2100, 3100, 4100, 5100], DARK_LIGHT, schemes=["dark"] * 5, page="777777")
        found = omarchy.failures(omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000], DARK_LIGHT, lines, 0))
        self.assertIn("catppuccin-latte: light，应用显示 dark", found)
        self.assertIn("catppuccin: 标题对比度 3.1", found)

    def test_a_max_the_window_held_before_the_switch_is_not_its_own(self):
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000], DARK_LIGHT,
                                run([1100, 2100, 3100, 4100, 5100], DARK_LIGHT, slow=3), 0)
        frames = [s["frames"] for s in record["switches"]]
        self.assertEqual([f["own_max"] for f in frames], [1.0, None, 12.0, None, None])
        self.assertIn("max 不可归属（标记前窗口已有 12.00ms）", omarchy.frames_text(frames[3]))

    def test_fewer_than_five_switches_or_one_mode_fails(self):
        record = omarchy.report(THEMES[:4:2], [1000, 2000], ["dark", "dark"], run([1100, 2100], ["dark", "dark"]), 0)
        self.assertEqual(omarchy.failures(record), ["2 次切换，明暗 ['dark']"])

    def test_a_switch_the_test_never_saw_has_no_time(self):
        record = omarchy.report(THEMES, [1000, 2000, 3000, 4000, 5000], DARK_LIGHT,
                                run([1100, 2100, 3100, 4100], DARK_LIGHT), 0)
        self.assertIsNone(record["switches"][4]["ms"])
        self.assertIn("nord: None ms", omarchy.failures(record))
        self.assertIn("nord: dark，应用显示 None", omarchy.failures(record))


if __name__ == "__main__":
    unittest.main()
