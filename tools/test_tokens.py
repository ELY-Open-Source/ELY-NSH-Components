import copy
import json
import unittest

import tokens


class TokensTest(unittest.TestCase):
    def setUp(self):
        self.tokens = json.loads(tokens.TOKENS.read_text(encoding="utf-8"))

    def test_outputs_are_fresh(self):
        for path, text in tokens.outputs(tokens.load()).items():
            self.assertEqual(path.read_text(encoding="utf-8"), text, path.name)

    def test_rejects_missing_source(self):
        bad = copy.deepcopy(self.tokens)
        bad["space"]["1"]["source"] = []
        self.assertRaisesRegex(ValueError, "space.1", tokens.validate, bad)

    def test_rejects_image_out_of_range(self):
        bad = copy.deepcopy(self.tokens)
        bad["radius"]["key"]["source"][0]["image"] = 11
        self.assertRaisesRegex(ValueError, "radius.key", tokens.validate, bad)

    def test_rejects_unknown_rule(self):
        bad = copy.deepcopy(self.tokens)
        bad["color"]["vermilion-text"]["rule"] = "R99"
        self.assertRaisesRegex(ValueError, "R99", tokens.validate, bad)

    def test_rejects_unknown_role_color(self):
        bad = copy.deepcopy(self.tokens)
        bad["roles"]["accent"]["dark"] = "teal"
        self.assertRaisesRegex(ValueError, "roles.accent.dark", tokens.validate, bad)

    def test_rejects_low_text_contrast(self):
        bad = copy.deepcopy(self.tokens)
        bad["roles"]["muted-foreground"]["value"] = "gray"
        self.assertRaisesRegex(ValueError, "light text muted-foreground on background", tokens.validate, bad)

    def test_rejects_low_graphic_contrast_in_dark(self):
        bad = copy.deepcopy(self.tokens)
        bad["roles"]["border"]["dark"] = "graphite"
        self.assertRaisesRegex(ValueError, "dark graphic border on background", tokens.validate, bad)

    def test_every_theme_sets_every_role(self):
        self.assertEqual(len(self.tokens["themes"]), 10)
        for theme in self.tokens["themes"]:
            css = tokens.theme_vars(self.tokens, theme)
            for mode in ("light", "dark"):
                self.assertEqual(set(css[mode]), set(self.tokens["roles"]), f"{theme} {mode}")

    def test_base_theme_keeps_reference_colors(self):
        light = tokens.theme_vars(self.tokens, "orthographic")["light"]
        self.assertEqual(light["background"], "#EAE9E4")
        self.assertEqual(light["destructive"], "#C43400")

    def test_rejects_stale_derived_color(self):
        bad = copy.deepcopy(self.tokens)
        bad["color"]["gray-text"]["value"] = "#5C5A55"
        self.assertRaisesRegex(ValueError, "color.gray-text", tokens.validate, bad)

    def test_r16_switches_text_on_dark_accent(self):
        light = tokens.theme_vars(self.tokens, "cobalt")["light"]
        self.assertEqual(light["accent-foreground"], tokens.palette(self.tokens, 216)["bone"])

    def test_r16_moves_fill_when_no_text_color_fits(self):
        dark = tokens.theme_vars(self.tokens, "cobalt")["dark"]
        self.assertNotEqual(dark["accent"], tokens.palette(self.tokens, 216)["vermilion-graphic-dark"])
        self.assertGreaterEqual(tokens.contrast(dark["accent-foreground"], dark["accent"]), 4.5)

    def test_every_role_has_a_function(self):
        rust = tokens.rust(self.tokens)
        for role in self.tokens["roles"]:
            self.assertIn(f'role("{role}")', rust)


if __name__ == "__main__":
    unittest.main()
