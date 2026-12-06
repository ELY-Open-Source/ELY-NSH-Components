import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).parent))

import snap  # noqa: E402

FLOORS = ["foreground background 4.5", "muted-foreground muted 4.5", "border background 3"]
PALETTE = {"foreground": "#0a0a0aff", "background": "#ffffffff", "muted-foreground": "#737373ff",
           "muted": "#f5f5f5ff", "border": "#8a8a8aff"}


def canvas(ground: str, size: int = 40) -> np.ndarray:
    return np.tile(np.array(snap.rgb(ground)[:3], dtype=np.int16), (size, size, 1))


def paint(pixels: np.ndarray, color: str, box: tuple[int, int, int, int]) -> None:
    y0, x0, y1, x1 = box
    pixels[y0:y1, x0:x1] = snap.rgb(color)[:3]


class ContrastTest(unittest.TestCase):
    def test_listed_pairs_above_their_floors_pass(self):
        pixels = canvas("#ffffff")
        paint(pixels, "#0a0a0a", (10, 10, 14, 30))
        paint(pixels, "#8a8a8a", (20, 0, 21, 40))
        self.assertEqual(snap.contrast_failures(pixels, PALETTE, FLOORS), [])

    def test_a_front_on_a_ground_it_is_not_listed_with_is_held_to_its_floor(self):
        pixels = canvas("#ffffff")
        paint(pixels, "#f5f5f5", (0, 0, 40, 20))
        paint(pixels, "#ffffff", (10, 4, 14, 16))
        palette = {**PALETTE, "muted-foreground": "#c8c8c8ff"}
        paint(pixels, "#c8c8c8", (10, 4, 14, 16))
        failures = snap.contrast_failures(pixels, palette, FLOORS)
        self.assertTrue(failures)
        self.assertEqual(failures[0]["front"], ["muted-foreground"])
        self.assertEqual(failures[0]["floor"], 4.5)

    def test_two_grounds_side_by_side_are_not_a_pair(self):
        pixels = canvas("#ffffff")
        paint(pixels, "#f5f5f5", (0, 0, 40, 20))
        paint(pixels, "#0a0a0a", (30, 25, 34, 38))
        self.assertEqual(snap.contrast_failures(pixels, PALETTE, FLOORS), [])

    def test_antialiased_pixels_match_no_token(self):
        pixels = canvas("#ffffff")
        paint(pixels, "#dcdcdc", (10, 10, 12, 30))
        self.assertEqual(snap.contrast_failures(pixels, {**PALETTE, "foreground": "#dcdcdcff"}, FLOORS)[0]["front"],
                         ["foreground"])
        pixels = canvas("#ffffff")
        paint(pixels, "#dddddd", (10, 10, 11, 11))
        self.assertEqual(snap.contrast_failures(pixels, {**PALETTE, "foreground": "#dcdcdcff"}, FLOORS), [])

    def test_a_picture_without_the_palette_fails(self):
        pixels = canvas("#fefefe")
        paint(pixels, "#0b0b0b", (10, 10, 14, 30))
        self.assertIn("error", snap.contrast_failures(pixels, {**PALETTE, "background": "#f0f0f0ff",
                                                               "foreground": "#303030ff"}, FLOORS)[0])

    def test_the_ratio_is_measured_on_the_rendered_pixels(self):
        pixels = canvas("#ffffff")
        paint(pixels, "#797979", (10, 10, 16, 20))
        palette = {**PALETTE, "foreground": "#767676ff"}
        failures = snap.contrast_failures(pixels, palette, FLOORS)
        self.assertEqual(failures[0]["front"], ["foreground"])
        self.assertEqual(failures[0]["ratio"], 4.35)

    def test_a_front_in_its_grounds_color_fails(self):
        pixels = canvas("#ffffff")
        failures = snap.contrast_failures(pixels, {**PALETTE, "foreground": "#ffffffff"}, FLOORS)
        self.assertIn({"front": ["foreground"], "ground": ["background"], "ratio": 1.0, "floor": 4.5, "pixels": 0},
                      failures)

    def test_scattered_shades_below_the_floor_fail(self):
        pixels = canvas("#ffffff")
        for i, shade in enumerate(["#9a9a9a", "#9b9b9b", "#9c9c9c", "#9d9d9d"]):
            paint(pixels, shade, (10 + 4 * i, 10, 11 + 4 * i, 13))
        failures = snap.contrast_failures(pixels, {**PALETTE, "foreground": "#9b9b9bff"}, FLOORS)
        self.assertEqual(failures[0]["front"], ["foreground"])

    def test_a_partial_run_shoots_elsewhere(self):
        self.assertNotEqual(snap.shots_dir("windows", "Knob"), snap.shots_dir("windows", None))
        partial = snap.test_source([{"name": "Knob"}], ["moss"], "windows", snap.shots_dir("windows", "Knob"))
        self.assertNotIn(".nsh/snapshots/windows", partial)

    def test_ratio_matches_wcag(self):
        self.assertAlmostEqual(snap.ratio((0, 0, 0), (255, 255, 255)), 21.0, places=2)
        self.assertAlmostEqual(snap.ratio((118, 118, 118), (255, 255, 255)), 4.54, places=2)


class PlumbingTest(unittest.TestCase):
    def test_shots_take_the_palette_logged_last(self):
        transcript = [
            ' info js @@snap floors ["foreground background 4.5"]\n',
            ' info js @@snap palette {"theme": "moss", "scheme": "light", "palette": {"foreground": "#000000ff"}}\n',
            ' info js @@snap palette {"theme": "moss", "scheme": "dark", "palette": {"foreground": "#111111ff"}}\n',
            '@@snap shot {"name": "Knob", "theme": "moss", "scheme": "dark", "path": "x.png"}\n',
        ]
        shot = snap.shots_of(transcript)[0]
        self.assertEqual(shot["palette"], {"foreground": "#111111ff"})
        self.assertEqual(shot["theme"], "moss")

    def test_a_shot_of_another_theme_than_its_palette_is_an_error(self):
        transcript = [
            ' info js @@snap floors ["foreground background 4.5"]\n',
            ' info js @@snap palette {"theme": "graphite", "scheme": "light", "palette": {}}\n',
            '@@snap shot {"name": "Knob", "theme": "moss", "scheme": "dark", "path": "x.png"}\n',
        ]
        with self.assertRaises(RuntimeError):
            snap.shots_of(transcript)

    def test_a_failed_theme_switch_is_an_error(self):
        with self.assertRaises(RuntimeError):
            snap.shots_of([' info js @@snap failed {"theme": "moss", "error": "no theme"}\n'])

    def test_missing_repeated_and_fileless_shots_are_reported(self):
        shot = {"name": "Knob", "theme": "moss", "scheme": "light", "path": "no/such.png"}
        gaps = snap.missing_shots(["Knob"], ["moss"], [shot, shot])
        self.assertEqual(gaps["missing"], [("Knob", "moss", "dark")])
        self.assertEqual(gaps["repeated"], [("Knob", "moss", "light")])
        self.assertEqual(gaps["no file"], ["no/such.png", "no/such.png"])
        self.assertEqual(snap.missing_shots([], [], []), {})

    def test_a_shot_before_any_palette_is_an_error(self):
        with self.assertRaises(RuntimeError):
            snap.shots_of(['@@snap shot {"name": "K", "theme": "t", "scheme": "light", "path": "x"}\n'])

    def test_theme_ids_follow_the_crate(self):
        self.assertEqual(snap.theme_ids()[0], "graphite")
        self.assertEqual(len(snap.theme_ids()), 10)

    def test_test_source_shoots_every_theme_in_both_appearances(self):
        source = snap.test_source([{"name": "Knob"}], ["graphite", "moss"], "android", snap.shots_dir("android", None))
        self.assertIn('["graphite", "moss"]', source)
        self.assertIn('["light", "dark"]', source)
        self.assertNotIn("width", source)
        self.assertIn("width: 1200", snap.test_source([{"name": "Knob"}], ["graphite"], "windows", snap.shots_dir("windows", None)))


if __name__ == "__main__":
    unittest.main()
