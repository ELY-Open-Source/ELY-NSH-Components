import unittest

import contrast


class ContrastTest(unittest.TestCase):
    def test_wcag_extremes(self):
        self.assertAlmostEqual(contrast.contrast("#000000", "#FFFFFF"), 21.0)
        self.assertAlmostEqual(contrast.contrast("#777777", "#777777"), 1.0)

    def test_adjust_darkens_on_light_and_lightens_on_dark(self):
        light = contrast.adjust("#FF4400", "#EAE9E4", 4.5)
        dark = contrast.adjust("#FF4400", "#2D2C2A", 4.5)
        self.assertEqual(light, "#C43400")
        self.assertGreater(contrast.luminance(dark), contrast.luminance("#FF4400"))

    def test_adjust_keeps_a_passing_color(self):
        self.assertEqual(contrast.adjust("#111111", "#EAE9E4", 4.5), "#111111")

    def test_rotate_keeps_lightness(self):
        self.assertEqual(contrast.rotate("#FF4400", 0), "#FF4400")
        self.assertEqual(contrast.rotate("#FF0000", 120), "#00FF00")

    def test_failures_reports_mode_and_pair(self):
        css = {"light": {"a": "#777777", "b": "#888888"}, "dark": {"a": "#000000", "b": "#FFFFFF"}}
        found = contrast.failures(css, {"text": [["a", "b"]], "graphic": []})
        self.assertEqual(len(found), 1)
        self.assertTrue(found[0].startswith("light text a on b"))


if __name__ == "__main__":
    unittest.main()
